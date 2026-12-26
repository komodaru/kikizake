//! The TLA+ specifications (spec/tla/) against the models: TLC dumps every reachable state of a
//! spec (`-dump`), each with `log`, the behavior that reached it as case-language lines ("> " and
//! a call) and the lines the executor prints for them. `kikizake tla <dump>` runs each state's
//! calls through the model as one case and compares what it prints with the spec's lines
//! (spec/tla/README.md).

use std::path::Path;

/// each state's log: its quoted strings in order
pub fn logs(dump: &str) -> Result<Vec<Vec<String>>, String> {
    let mut states = Vec::new();
    let dump = dump.trim();
    if !dump.starts_with("State ") {
        return Err("expected a TLC state dump".into());
    }
    for block in dump.split("\nState ") {
        let (header, body) = block.split_once('\n').ok_or("state missing its variables")?;
        let (_, rest) = body.split_once("/\\ log = ").ok_or_else(|| format!("{header}: missing log"))?;
        let tuple = rest.split("\n/\\ ").next().unwrap_or(rest).trim();
        let mut items = tuple.strip_prefix("<<").and_then(|t| t.strip_suffix(">>"))
            .ok_or_else(|| format!("{header}: malformed log tuple"))?.trim();
        let mut lines = Vec::new();
        while !items.is_empty() {
            let (line, tail) = items.strip_prefix('"').and_then(|t| t.split_once('"'))
                .ok_or_else(|| format!("{header}: expected a quoted log entry"))?;
            lines.push(line.to_owned());
            if tail.trim().is_empty() { break; }
            items = tail.trim_start().strip_prefix(',').ok_or("expected a log separator")?.trim_start();
            if items.is_empty() { return Err("missing final log entry".into()); }
        }
        states.push(lines);
    }
    Ok(states)
}

/// (states checked, how many differ, the first differences)
pub fn check(dump: &str) -> Result<(usize, usize, Vec<String>), String> {
    let mut bad = Vec::new();
    let mut differ = 0;
    let all = logs(dump)?;
    for log in &all {
        let mut text = String::from("case tla\n");
        let mut want = Vec::new();
        // (a log entry "# arch 64" (or 32) runs the state as that executor's model; x86 else)
        let mut arch = 32;
        let mut expected_end = crate::model::Ended::Next;
        for l in log {
            if expected_end != crate::model::Ended::Next {
                return Err("log entry after terminal state".into());
            }
            if l == "# crash" {
                expected_end = crate::model::Ended::Crash;
                continue;
            }
            if let Some(a) = l.strip_prefix("# arch ") {
                arch = match a {
                    "32" => 32,
                    "64" => 64,
                    _ => return Err(format!("bad arch entry {l:?}")),
                };
                continue;
            }
            match l.strip_prefix("> ") {
                Some(call) => {
                    text += call;
                    text += "\n";
                }
                None => want.push(l.clone()),
            }
        }
        text += "end\n";
        let cases = crate::case::checked_cases(&text)?;
        let [case] = cases.as_slice() else { return Err("expected one case per TLC state".into()) };
        let (got, ended) = crate::model::ModelContext::recorded(arch, "").evaluate(|| crate::model::run_case_ended(case));
        if ended == expected_end && got.as_ref() == Ok(&want) {
            continue;
        }
        differ += 1;
        if bad.len() < 10 {
            bad.push(format!("{}\n  spec:  {:?} ({expected_end:?})\n  model: {:?} ({ended:?})", text.trim_end(), want, got));
        }
    }
    Ok((all.len(), differ, bad))
}

// TLC's dump is a function of the jar, the configuration and the modules it reads, never of the
// models. So a dump is kept beside the exact inputs that made it and TLC runs again only when
// they change; the replay against the models, which is what a change to the code can break, runs
// every state of every configuration every time.

/// every byte TLC's answer for `<stem>.cfg` depends on: the jar (by length and hash), the
/// configuration, and each module of the spec directory it reaches through EXTENDS and INSTANCE
fn inputs(jar: &[u8], specs: &Path, stem: &str) -> Result<String, String> {
    let read = |name: String| {
        let path = specs.join(name);
        std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let hash = jar.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    let mut key = format!("jar {} {hash:016x}\n", jar.len());
    let cfg = read(format!("{stem}.cfg"))?;
    key += &format!("{stem}.cfg {}\n{cfg}", cfg.len());
    let mut modules = vec![stem.to_owned()];
    let mut next = 0usize;
    while let Some(module) = modules.get(next).cloned() {
        next = next.saturating_add(1);
        let text = read(format!("{module}.tla"))?;
        key += &format!("{module}.tla {}\n{text}", text.len());
        // (every word of the module that names another module of the directory: more than
        // EXTENDS and INSTANCE name, never less)
        for word in text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if !word.is_empty() && !modules.iter().any(|m| m == word) && specs.join(format!("{word}.tla")).is_file() {
                modules.push(word.to_owned());
            }
        }
    }
    Ok(key)
}

type Results = Vec<(String, Result<(bool, usize), String>)>;

/// runs TLC: (the spec directory, the configuration's stem, where the dump goes)
type Tlc<'a> = dyn Fn(&Path, &str, &Path) -> Result<(), String> + Sync + 'a;

/// one configuration: (its dump reused, states replayed)
fn spec(jar: &[u8], specs: &Path, stem: &str, dumps: &Path, tlc: &Tlc) -> Result<(bool, usize), String> {
    let key = inputs(jar, specs, stem)?;
    let dump = dumps.join(format!("{stem}.dump"));
    let kept = dumps.join(format!("{stem}.inputs"));
    let reused = dump.is_file() && std::fs::read_to_string(&kept).is_ok_and(|k| k == key);
    if !reused {
        // (the record goes first and comes back only after TLC has passed, so a run that stopped
        // half way leaves no dump that a later run would trust)
        match std::fs::remove_file(&kept) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("{}: {e}", kept.display())),
            _ => {}
        }
        tlc(specs, stem, &dump)?;
    }
    let text = std::fs::read_to_string(&dump).map_err(|e| format!("{}: {e}", dump.display()))?;
    let (states, differ, bad) = check(&text)?;
    if !reused {
        std::fs::write(&kept, key).map_err(|e| format!("{}: {e}", kept.display()))?;
    }
    if differ > 0 {
        return Err(format!("{}\n{states} states, {differ} differ from the model", bad.join("\n")));
    }
    if states == 0 {
        return Err("no state to replay".into());
    }
    Ok((reused, states))
}

/// every `.cfg` of the spec directory, in name order, with its result
fn all(jar: &[u8], specs: &Path, dumps: &Path, tlc: &Tlc) -> Result<Results, String> {
    let mut stems = Vec::new();
    for entry in std::fs::read_dir(specs).map_err(|e| format!("{}: {e}", specs.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|x| x == "cfg") {
            stems.push(path.file_stem().and_then(|s| s.to_str()).ok_or("a configuration's name is not text")?.to_owned());
        }
    }
    stems.sort();
    if stems.is_empty() {
        return Err(format!("{}: no TLA+ configuration", specs.display()));
    }
    std::fs::create_dir_all(dumps).map_err(|e| format!("{}: {e}", dumps.display()))?;
    let results = crate::ordered_parallel::map(&stems, |stem| spec(jar, specs, stem, dumps, tlc));
    Ok(stems.into_iter().zip(results).collect())
}

fn java(jar: &Path, specs: &Path, stem: &str, dump: &Path) -> Result<(), String> {
    let meta = std::env::temp_dir().join(format!("tlc-{}-{stem}", std::process::id()));
    let out = std::process::Command::new("java")
        .args(["-Xmx3g", "-XX:+UseParallelGC", "-cp"])
        .arg(jar)
        .args(["tlc2.TLC", "-workers", "2", "-metadir"])
        .arg(&meta)
        .arg("-dump")
        .arg(dump)
        .args(["-config", &format!("{stem}.cfg"), &format!("{stem}.tla")])
        .current_dir(specs)
        .output()
        .map_err(|e| format!("java: {e}"))?;
    if meta.exists() {
        std::fs::remove_dir_all(&meta).map_err(|e| format!("{}: {e}", meta.display()))?;
    }
    if !out.status.success() {
        return Err(format!("TLC: {}\n{}{}", out.status, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)));
    }
    Ok(())
}

fn every(jar: &str, specs: &str, dumps: &str) -> i32 {
    let run = || {
        // (TLC runs inside the spec directory, so the paths it is given must not be relative)
        let absolute = |p: &str| std::path::absolute(p).map_err(|e| format!("{p}: {e}"));
        let (jar, specs, dumps) = (absolute(jar)?, absolute(specs)?, absolute(dumps)?);
        let bytes = std::fs::read(&jar).map_err(|e| format!("{}: {e}", jar.display()))?;
        all(&bytes, &specs, &dumps, &|specs, stem, dump| java(&jar, specs, stem, dump))
    };
    let results = match run() {
        Ok(results) => results,
        Err(e) => { eprintln!("{e}"); return 2; }
    };
    let mut failed = false;
    for (stem, result) in results {
        match result {
            Ok((reused, states)) => println!("{stem}: {states} states, 0 differ from the model{}", if reused { " (TLC's dump kept)" } else { "" }),
            Err(e) => {
                println!("{stem}: {e}");
                failed = true;
            }
        }
    }
    i32::from(failed)
}

pub fn main(args: &[&str]) -> i32 {
    let dump = match args {
        [dump] => dump,
        ["--all", jar, specs, dumps] => return every(jar, specs, dumps),
        _ => {
            eprintln!("usage: kikizake tla <TLC -dump file> | --all <tla2tools.jar> <spec directory> <dump directory>");
            return 2;
        }
    };
    let result = std::fs::read_to_string(dump).map_err(|e| e.to_string()).and_then(|text| check(&text));
    let (n, differ, bad) = match result {
        Ok(result) => result,
        Err(e) => { eprintln!("{dump}: {e}"); return 2; }
    };
    for b in &bad {
        println!("{b}");
    }
    println!("{n} states, {differ} differ from the model");
    (differ > 0) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const GOOD: &str = "State 1:\n/\\ log = <<\"> dib 0 8 8 32\">>\n";

    /// runs `all` with a TLC that writes `dump` (None: it fails); the stems it was asked for
    fn run(jar: &[u8], dir: &Path, dump: Option<&str>) -> (Vec<String>, Results) {
        let asked = Mutex::new(Vec::new());
        let results = all(jar, &dir.join("specs"), &dir.join("dumps"), &|_, stem, out| {
            asked.lock().expect("lock").push(stem.to_owned());
            let text = dump.ok_or("TLC: invariant violated")?;
            std::fs::write(out, text).map_err(|e| e.to_string())
        })
        .expect("specs");
        let mut asked = asked.into_inner().expect("lock");
        asked.sort();
        (asked, results)
    }

    #[test]
    fn a_dump_is_reused_only_while_everything_tlc_read_is_unchanged() {
        let dir = std::env::temp_dir().join(format!("kikizake-tla-{}", std::process::id()));
        let specs = dir.join("specs");
        std::fs::create_dir_all(&specs).expect("dir");
        let write = |name: &str, text: &str| std::fs::write(specs.join(name), text).expect("write");
        write("A.cfg", "MaxOps = 1");
        write("A.tla", "EXTENDS Integers, Base");
        write("B.cfg", "MaxOps = 1");
        write("B.tla", "EXTENDS Integers");
        write("Base.tla", "EXTENDS Integers");
        let both = || vec!["A".to_owned(), "B".to_owned()];
        let a = || vec!["A".to_owned()];

        let (asked, results) = run(b"jar", &dir, Some(GOOD));
        assert_eq!(asked, both());
        assert_eq!(results.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>(), [Ok((false, 1)), Ok((false, 1))]);
        let (asked, results) = run(b"jar", &dir, Some(GOOD));
        assert!(asked.is_empty());
        assert_eq!(results.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>(), [Ok((true, 1)), Ok((true, 1))]);

        // a module another one extends, the module, the configuration, the jar
        write("Base.tla", "EXTENDS Naturals");
        assert_eq!(run(b"jar", &dir, Some(GOOD)).0, a());
        write("A.tla", "EXTENDS Base");
        assert_eq!(run(b"jar", &dir, Some(GOOD)).0, a());
        write("A.cfg", "MaxOps = 2");
        assert_eq!(run(b"jar", &dir, Some(GOOD)).0, a());
        assert_eq!(run(b"jaR", &dir, Some(GOOD)).0, both());

        // a TLC that fails leaves nothing to trust, even beside the old dump
        write("A.cfg", "MaxOps = 3");
        assert!(run(b"jaR", &dir, None).1[0].1.is_err());
        write("A.cfg", "MaxOps = 2");
        assert_eq!(run(b"jaR", &dir, Some(GOOD)).0, a());

        // a kept dump is still replayed: one the models disagree with fails every time, and a
        // dump with no state is no pass
        let wrong = "State 1:\n/\\ log = <<\"> dib 0 8 8 32\", \"not the model's answer\">>\n";
        std::fs::write(dir.join("dumps").join("A.dump"), wrong).expect("write");
        assert!(run(b"jaR", &dir, Some(GOOD)).1[0].1.as_ref().is_err_and(|e| e.contains("1 differ")));
        std::fs::write(dir.join("dumps").join("A.dump"), "").expect("write");
        assert!(run(b"jaR", &dir, Some(GOOD)).1[0].1.is_err());

        // and a directory with no configuration proves nothing
        std::fs::remove_file(specs.join("A.cfg")).expect("remove");
        std::fs::remove_file(specs.join("B.cfg")).expect("remove");
        assert!(all(b"jaR", &specs, &dir.join("dumps"), &|_, _, _| Ok(())).is_err());

        std::fs::remove_dir_all(&dir).expect("remove");
    }
}
