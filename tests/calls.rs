//! shirusu's recordings of the executor on Windows (calls/, src/calls.rs) against the cases:
//! every case line spec/calls.txt names made its call with the case's arguments, x86 and x86-64
//! made the same calls, and recording did not change what the executor printed. A recording made
//! from other cases than the current ones waits for the shirusu workflow to record them again.
use std::path::PathBuf;

#[test]
fn recordings_match_the_cases() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // (the whole set: every suite of spec/calls-suites.txt on each architecture, current)
    let required = kikizake::calls::required(&root).unwrap_or_else(|e| panic!("{e}"));
    let c = kikizake::calls::check_complete(&root.join("calls"), &root, &required);
    eprint!("{}", c.report());
    assert!(c.problems() == 0, "{} problems (above)", c.problems());
}

/// the whole set's check fails where the review of 8480456 (5.3) found the partial one
/// passing: a directory of one recording, and that recording's src and shirusu made obsolete
#[test]
fn incomplete_or_stale_sets_fail() {
    use kikizake::calls::{check_complete, CasesHash, Wanted};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let tmp = std::env::temp_dir().join(format!("kikizake-calls-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let rec = std::fs::read_to_string(root.join("calls/gdi-32.txt")).unwrap();
    let head = rec.lines().next().unwrap().to_string();
    let field = |k: &str| head.split(' ').skip_while(|w| *w != k).nth(1).unwrap().to_string();
    let cases = std::fs::read_to_string(root.join("cases/gdi.txt")).unwrap();
    let want = |n: &str| (n.to_string(), Wanted { cases: CasesHash::of(&cases), src: field("src"), shirusu: field("shirusu") });
    std::fs::write(tmp.join("gdi-32.txt"), &rec).unwrap();
    // (as recorded: no problem of its own; the other architecture missing is one)
    let ok = check_complete(&tmp, &root, &[want("gdi-32")]);
    assert!(ok.missing.is_empty(), "{}", ok.report());
    let one = check_complete(&tmp, &root, &[want("gdi-32"), want("gdi-64")]);
    assert_eq!(one.missing.len(), 1, "{}", one.report());
    assert!(one.missing[0].starts_with("gdi-64:"));
    // (another source and shirusu in the header: stale)
    let old = rec.replacen(&format!(" src {} ", field("src")), " src obsolete ", 1).replacen(&format!(" shirusu {} ", field("shirusu")), " shirusu obsolete ", 1);
    std::fs::write(tmp.join("gdi-32.txt"), old).unwrap();
    let stale = check_complete(&tmp, &root, &[want("gdi-32")]);
    assert_eq!(stale.missing.len(), 2, "{}", stale.report());
    assert!(stale.problems() >= 2);
    // (nothing required is no complete set)
    assert!(!check_complete(&tmp, &root, &[]).missing.is_empty());
    std::fs::remove_dir_all(&tmp).unwrap();
}

/// a recording under another suite's or architecture's name fails, though every required file
/// is there and current (the review of 84b05c8, 4.2: the ten 32-bit recordings copied to both
/// names gave 0 problems)
#[test]
fn recordings_under_another_name_fail() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let required = kikizake::calls::required(&root).unwrap();
    let tmp = std::env::temp_dir().join(format!("kikizake-calls-names-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let mut copied = 0;
    for (n, _) in &required {
        let from = match n.strip_suffix("-64") {
            Some(s) => format!("{s}-32"),
            None => n.clone(),
        };
        std::fs::copy(root.join(format!("calls/{from}.txt")), tmp.join(format!("{n}.txt"))).unwrap();
        copied += usize::from(from != *n);
    }
    assert!(copied >= 10, "{copied}");
    let c = kikizake::calls::check_complete(&tmp, &root, &required);
    let renamed = c.ops.iter().filter(|o| o.contains("its header says it records")).count();
    assert_eq!(renamed, copied, "{}", c.report());
    assert!(c.problems() >= copied);
    // (the names themselves: a suite and 32 or 64)
    assert!(kikizake::calls::RecName::parse("gdi-32").is_ok());
    for bad in ["gdi", "gdi-86", "-32", "gdi 1-64"] {
        assert!(kikizake::calls::RecName::parse(bad).is_err(), "{bad}");
    }
    std::fs::remove_dir_all(&tmp).unwrap();
}

/// A synthetic pair isolates source attribution and the cross-architecture
/// rule from the recorded calls/ set. An unrelated API or case, a different
/// argument, or equal but wrong errors must still be a mismatch.
#[test]
fn dib_limit_errors_require_the_right_case_and_call() {
    use kikizake::calls::{CasesHash, Wanted, check_complete};
    use std::fs;
    let root = std::env::temp_dir().join(format!("kikizake-dib-limit-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for dir in ["cases", "calls", "spec"] {
        fs::create_dir(root.join(dir)).unwrap();
    }
    fs::write(root.join("spec/arch.txt"), "").unwrap();
    fs::write(root.join("spec/calls.txt"), "dib - new@1\n").unwrap();
    let pair = |dib: &str, a: &str, b: &str| {
        let input = format!("case arbitrary\ndib 0 {dib}\ngetpixel 0 0 0\nend\n");
        fs::write(root.join("cases/gdi.txt"), &input).unwrap();
        let cases = CasesHash::of(&input);
        let hash = cases.0;
        for (bits, call) in [(32, a), (64, b)] {
            let trace = format!("kikizake calls gdi-{bits} cases {hash:016x} src test shirusu test stdout same events 6 other 0
case arbitrary
bad 3
CreateCompatibleDC(h0) = h1
{call}
DeleteDC(h1) = 1
");
            fs::write(root.join(format!("calls/gdi-{bits}.txt")), trace).unwrap();
        }
        let required = [32, 64].map(|bits| {
            (format!("gdi-{bits}"), Wanted { cases, src: "test".into(), shirusu: "test".into() })
        });
        check_complete(&root.join("calls"), &root, &required)
    };
    let a = "CreateDIBSection(h1,p,0,p,h0,0) = h0 ! 8";
    let b = "CreateDIBSection(h1,p,0,p,h0,0) = h0 ! 87";
    let at = "1024 524288 32";
    for dib in [at, "4 -178956971 24 bu", "536870912 1 32", "1 1073741823 1"] {
        let c = pair(dib, a, b);
        assert_eq!(c.problems(), 0, "{dib}: {}", c.report());
        assert_eq!(c.failures.len(), 2);
    }
    for dib in ["1024 524287 32", "1024 1048576 32", "1024 524288 33", "1024 750000 24 565"] {
        assert_eq!(pair(dib, a, b).arch.len(), 1, "{dib}");
    }
    for (x, y) in [(b, a), (a, a), (b, b)] {
        assert_eq!(pair(at, x, y).arch.len(), 1);
    }
    assert_eq!(pair(at, &a.replace("h1", "h2"), &b.replace("h1", "h2")).arch.len(), 1);
    for changed in [b.replace("h1", "h2"), b.replace("= h0", "= h2"), b.replace("CreateDIBSection", "Other")] {
        assert_eq!(pair(at, a, &changed).arch.len(), 1, "{changed}");
    }
    fs::remove_dir_all(root).unwrap();
}
