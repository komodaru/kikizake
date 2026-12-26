//! What Lean has already answered. A mirror's Lean answers are a function of the Lean sources and
//! of the arguments, so once a run of `mirror` agreed with the model, the agreement is recorded as
//! (the sources' hash, the mirror, a hash of its arguments, a hash of the answers). While the
//! model still gives those answers for those arguments under those sources, Lean would answer the
//! same again and is not asked; anything else (an edited Lean file, a new argument, one different
//! answer) leaves the mirror pending, and only pending mirrors go to Lean. The model's side of all
//! mirrors takes seconds, Lean's takes an hour of CPU.

use super::Mirror;
use std::collections::BTreeSet;
use std::path::Path;

/// FNV-1a over 64-bit words (nothing here is adversarial: it tells whether something changed)
#[derive(Clone, Copy)]
struct Hash(u64);

impl Hash {
    const NEW: Self = Self(0xcbf2_9ce4_8422_2325);

    fn word(&mut self, w: u64) {
        self.0 = (self.0 ^ w).wrapping_mul(0x100_0000_01b3);
    }

    fn length(&mut self, n: usize) {
        self.word(u64::try_from(n).unwrap_or(u64::MAX));
    }

    fn bytes(&mut self, b: &[u8]) {
        self.length(b.len());
        b.iter().for_each(|&x| self.word(u64::from(x)));
    }

    fn values(&mut self, v: &[i64]) {
        self.length(v.len());
        v.iter().for_each(|&x| self.word(x.cast_unsigned()));
    }
}

/// every file of the Lean project but what lake builds and the prose
pub(super) fn sources(dir: &Path) -> Result<u64, String> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))? {
            let p = e.map_err(|e| format!("{}: {e}", d.display()))?.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != ".lake") {
                    stack.push(p);
                }
            } else if p.extension().is_none_or(|x| x != "md") {
                files.push(p);
            }
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(format!("{}: no Lean source", dir.display()));
    }
    let mut hash = Hash::NEW;
    for p in &files {
        let name = p.strip_prefix(dir).map_err(|e| e.to_string())?.to_string_lossy().replace('\\', "/");
        hash.bytes(name.as_bytes());
        hash.bytes(&std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?);
    }
    Ok(hash.0)
}

/// the record's line for a mirror as the model answers it now
pub(super) fn line(sources: u64, m: &Mirror) -> String {
    let (mut arguments, mut answers) = (Hash::NEW, Hash::NEW);
    (m.inputs)(&mut |a| {
        arguments.values(a);
        match (m.model)(a) {
            Some(v) => answers.values(&v),
            None => answers.word(u64::MAX),
        }
    });
    format!("{sources:016x} {} {:016x} {:016x}", m.name, arguments.0, answers.0)
}

/// (the record's lines that still hold, the mirrors Lean has to answer)
pub(super) fn split<'a>(record: &str, sources: u64, mirrors: &[&'a Mirror]) -> (Vec<String>, Vec<&'a Mirror>) {
    let recorded: BTreeSet<&str> = record.lines().collect();
    let now = crate::ordered_parallel::map(mirrors, |m| line(sources, m));
    let (mut held, mut pending) = (Vec::new(), Vec::new());
    for (&m, l) in mirrors.iter().zip(now) {
        if recorded.contains(l.as_str()) {
            held.push(l);
        } else {
            pending.push(m);
        }
    }
    (held, pending)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lean::Domain;

    const fn mirror(inputs: fn(&mut dyn FnMut(&[i64])), model: fn(&[i64]) -> Option<Vec<i64>>) -> Mirror {
        Mirror { name: "t.m", lean: "spec/lean/T.lean", domain: Domain::Every("test"), inputs, model }
    }

    fn one(each: &mut dyn FnMut(&[i64])) {
        each(&[1]);
    }

    fn two(each: &mut dyn FnMut(&[i64])) {
        each(&[1]);
        each(&[2]);
    }

    fn same(a: &[i64]) -> Option<Vec<i64>> {
        Some(a.to_vec())
    }

    fn other(a: &[i64]) -> Option<Vec<i64>> {
        Some(a.iter().map(|x| x.saturating_add(1)).collect())
    }

    #[test]
    fn a_record_holds_only_for_the_same_sources_arguments_and_answers() {
        let base = mirror(one, same);
        let record = line(7, &base);
        let pending = |sources, m: &Mirror| split(&record, sources, &[m]).1.len();
        assert_eq!(pending(7, &base), 0);
        assert_eq!(pending(8, &base), 1);
        assert_eq!(pending(7, &mirror(two, same)), 1);
        assert_eq!(pending(7, &mirror(one, other)), 1);
        assert_eq!(pending(7, &mirror(one, |_| None)), 1);
        assert_eq!(split("", 7, &[&base]).1.len(), 1);
        assert_eq!(split(&record, 7, &[&base]).0, std::slice::from_ref(&record));
    }

    #[test]
    fn the_sources_hash_follows_every_file_but_prose_and_builds() {
        let dir = std::env::temp_dir().join(format!("kikizake-lean-record-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(".lake")).expect("dir");
        let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).expect("write");
        write("A.lean", "a");
        let first = sources(&dir).expect("hash");
        write("README.md", "prose");
        write(".lake/built", "x");
        assert_eq!(sources(&dir).expect("hash"), first);
        write("lakefile.toml", "name");
        let with_lakefile = sources(&dir).expect("hash");
        assert_ne!(with_lakefile, first);
        write("A.lean", "b");
        assert_ne!(sources(&dir).expect("hash"), with_lakefile);
        std::fs::remove_dir_all(&dir).expect("remove");
        std::fs::create_dir_all(&dir).expect("dir");
        assert!(sources(&dir).is_err());
        std::fs::remove_dir_all(&dir).expect("remove");
    }
}
