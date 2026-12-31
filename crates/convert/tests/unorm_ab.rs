//! TEMPORARY PR1107 actual old/new production comparison. Delete before merge.
//! Cargo runs each integration binary serially; this separate binary has one
//! test. It builds two isolated copies from exact real source, not a local
//! approximation of a production function. No checkout or cache is modified.
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const NEXT_LIB: &str = include_str!("../src/lib.rs");
const NEXT_TESTS: &str = include_str!("float_laws.rs");
const EVERY: &str = include_str!("every/mod.rs");
const MANIFEST: &str = include_str!("../Cargo.toml");
const CONFIG: &str = include_str!("../../../.cargo/config.toml");
const TOOLCHAIN: &str = include_str!("../../../rust-toolchain.toml");
const BASE: &str = "42066e0d7e456413e16267d857a9ecf20b2b392c";
const TOOLCHAIN_VERSION: &str = "1.100.0";
const TARGET_TESTS: [&str; 2] = [
    "unorm_is_the_nearest_level_for_every_float",
    "unorm_never_decreases",
];

fn reverse(src: &str, next: &str, prior: &str) -> String {
    assert_eq!(src.matches(next).count(), 1, "expected unique reverse anchor");
    src.replacen(next, prior, 1)
}

fn old_lib() -> String {
    reverse(NEXT_LIB, r###"    // For a valid width, the f32 scale is at most 2^n (including
    // widths where it rounds up to that value). At or below 2^(-n-1)
    // the rounded product is at most 1/2, so ties-to-even is zero.
    // For n >= 64 keep the original scale computation and zero cutoff.
    let zero = if n < 64 { f32::from_bits(126u32.saturating_sub(n).wrapping_shl(23)) } else { 0.0 };
    if c <= zero {
        return 0;
    }"###, r###"    // At the clamped endpoints the product is exactly zero or the
    // integer-valued f32 scale. Only interior inputs need the rounding.
    if c <= 0.0 {
        return 0;
    }"###)
}

fn old_tests() -> String {
    reverse(NEXT_TESTS, r###"/// The tiny-input shortcut leaves the original f32 product and ties-even
/// rule unchanged, also for widths outside the usual channel formats.
#[test]
fn unorm_tiny_product_preserves_original_rounding() {
    let old = |c: f32, n: u32| {
        if c.is_nan() { return 0; }
        let m = ((1u64 << n) - 1) as f32;
        if c <= 0.0 { return 0; }
        let rounded = if c >= 1.0 { m } else { (c * m).round_ties_even() };
        rounded as u64
    };
    for n in 0..64u32 {
        let edge = f32::from_bits(126u32.saturating_sub(n) << 23);
        for c in [edge.next_down(), edge, edge.next_up(), 0.0, -0.0, f32::MIN_POSITIVE,
                  0.5, 1.0, f32::INFINITY, f32::NEG_INFINITY, f32::NAN, -f32::NAN] {
            assert_eq!(to_unorm(c, n), old(c, n), "width {n} bits {:08x}", c.to_bits());
        }
        // Cover every binary32 exponent and representative mantissas,
        // including both signs, subnormals and NaN payloads.
        for ex in 0..=255u32 {
            for man in [0, 1, 0x0f_ffff, 0x10_0000, 0x3f_ffff, 0x40_0000, 0x7f_fffe, 0x7f_ffff] {
                let bits = ex << 23 | man;
                for raw in [bits, bits | 0x8000_0000] {
                    let c = f32::from_bits(raw);
                    assert_eq!(to_unorm(c, n), old(c, n), "width {n} bits {raw:08x}");
                }
            }
        }
    }
    // The original scale expression is still reached (or skipped for NaN)
    // for n >= 64. Compare both successful and panicking behavior,
    // without depending on the build's overflow-check setting.
    for n in [64u32, 65, 127, u32::MAX] {
        let n = std::hint::black_box(n);
        for c in [0.0, -0.0, f32::from_bits(1), 0.25, -0.25, 0.5, 1.0,
                  f32::INFINITY, f32::NEG_INFINITY, f32::NAN, -f32::NAN] {
            let expected = std::panic::catch_unwind(|| old(c, n));
            let actual = std::panic::catch_unwind(|| to_unorm(c, n));
            match (actual, expected) {
                (Ok(a), Ok(b)) => assert_eq!(a, b, "width {n} bits {:08x}", c.to_bits()),
                (Err(_), Err(_)) => {}
                _ => panic!("unsupported width behavior differs: {n}, {:08x}", c.to_bits()),
            }
        }
    }
}

/// Check every adjacent pair in order. Each lane starts with its predecessor,"###, r###"/// Check every adjacent pair in order. Each lane starts with its predecessor,"###)
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn scratch() -> Scratch {
    let root = PathBuf::from(std::env::var_os("RUNNER_TEMP").expect("GitHub runner temp"));
    assert!(root.is_absolute(), "runner temp must be absolute");
    let root = root.canonicalize().unwrap();
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    for n in 0..100u32 {
        let dir = root.join(format!("kiki-unorm-ab-{}-{stamp}-{n}", std::process::id()));
        match fs::create_dir(&dir) {
            Ok(()) => return Scratch(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("create unique diagnostic directory: {e}"),
        }
    }
    panic!("could not create a unique diagnostic directory");
}

fn text(out: &[u8]) -> String {
    String::from_utf8(out.to_vec()).expect("UTF-8 command output")
}

fn emit(line: &str) {
    // Direct Write, not libtest-captured print macros.
    let mut out = std::io::stdout().lock();
    writeln!(out, "{line}").unwrap();
    out.flush().unwrap();
}

fn run(cmd: &Command, deadline: Instant, secs: u64, label: &str) -> Output {
    let remaining = deadline.saturating_duration_since(Instant::now()).as_secs();
    let limit = remaining.min(secs);
    assert!(limit > 0, "diagnostic time budget exhausted: {label}");
    let mut bounded = Command::new("/usr/bin/timeout");
    bounded.arg("--kill-after=5s").arg(format!("{limit}s"))
        .arg(cmd.get_program()).args(cmd.get_args());
    if let Some(dir) = cmd.get_current_dir() {
        bounded.current_dir(dir);
    }
    for (key, value) in cmd.get_envs() {
        if let Some(value) = value { bounded.env(key, value); }
        else { bounded.env_remove(key); }
    }
    let out = bounded.output().unwrap_or_else(|e| panic!("{label}: {e}"));
    assert!(out.status.success(), "{label} failed: {}
{}
{}", out.status,
        String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    out
}

fn blob(path: &Path, want: &str, deadline: Instant) {
    let mut cmd = Command::new("git");
    cmd.args(["hash-object", "--no-filters"]).arg(path);
    let out = run(&cmd, deadline, 15, "hash exact source");
    assert_eq!(text(&out.stdout).trim(), want, "source {}", path.display());
}

fn unexpected_config(start: &Path, allowed: &Path) {
    for dir in start.ancestors() {
        for file in [".cargo/config", ".cargo/config.toml"] {
            let path = dir.join(file);
            assert!(!path.exists() || path == allowed, "unexpected Cargo config: {}", path.display());
        }
    }
}

fn clean_profile_env() {
    for (key, value) in std::env::vars_os() {
        let key = key.to_string_lossy();
        let unexpected = matches!(key.as_ref(), "RUSTFLAGS" | "CARGO_ENCODED_RUSTFLAGS"
            | "CARGO_BUILD_RUSTFLAGS" | "CARGO_BUILD_TARGET" | "RUSTC_WRAPPER"
            | "RUSTC_WORKSPACE_WRAPPER" | "CARGO_BUILD_RUSTC" | "CARGO_BUILD_RUSTC_WRAPPER"
            | "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER" | "RUSTC_BOOTSTRAP"
            | "CARGO_INCREMENTAL" | "CARGO_BUILD_INCREMENTAL" | "CARGO_BUILD_BUILD_DIR")
            || key.starts_with("CARGO_PROFILE_")
            || (key.starts_with("CARGO_TARGET_") && (key.ends_with("_RUSTFLAGS")
                || key.ends_with("_LINKER") || key.ends_with("_RUNNER")));
        assert!(!unexpected || value.is_empty(), "unexpected compiler/profile override: {key}");
    }
    // Both copies override only target directory, never compilation flags.
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").expect("HOME")).join(".cargo"));
    for name in ["config", "config.toml"] {
        assert!(!home.join(name).exists(), "unexpected global Cargo config: {}", home.join(name).display());
    }
}

fn resolve_tool(name: &str, repo: &Path, deadline: Instant) -> PathBuf {
    let mut cmd = Command::new("rustup");
    cmd.current_dir(repo).args(["which", "--toolchain", TOOLCHAIN_VERSION, name]);
    let result = run(&cmd, deadline, 30, "resolve installed pinned tool");
    let path = PathBuf::from(text(&result.stdout).trim());
    assert!(path.is_absolute() && path.is_file(), "missing installed tool {name}");
    path.canonicalize().unwrap()
}

fn check_toolchain(repo: &Path, deadline: Instant) -> (PathBuf, PathBuf) {
    let cargo = resolve_tool("cargo", repo, deadline);
    let rustc = resolve_tool("rustc", repo, deadline);
    let actual_cargo = option_env!("CARGO").expect("outer Cargo executable");
    assert_eq!(Path::new(actual_cargo).canonicalize().unwrap(), cargo, "outer Cargo is not the installed pinned binary");
    for (name, expected) in [("cargo", &cargo), ("rustc", &rustc)] {
        let mut cmd = Command::new("rustup");
        cmd.current_dir(repo).args(["which", name]);
        let output = run(&cmd, deadline, 15, "workspace-selected tool");
        assert_eq!(PathBuf::from(text(&output.stdout).trim()).canonicalize().unwrap(), *expected);
    }
    if let Some(actual) = std::env::var_os("RUSTC").filter(|v| !v.is_empty()) {
        assert_eq!(PathBuf::from(actual).canonicalize().unwrap(), rustc, "outer RUSTC is not the installed pinned compiler");
    }
    let mut outer = Command::new(actual_cargo);
    outer.current_dir(repo).arg("--version");
    let mut pinned = Command::new(&cargo);
    pinned.current_dir(repo).arg("--version");
    let actual = text(&run(&outer, deadline, 15, "outer Cargo version").stdout);
    let expected = text(&run(&pinned, deadline, 15, "pinned Cargo version").stdout);
    assert_eq!(actual, expected);
    assert!(actual.starts_with("cargo 1.100.0 "));
    let outer_rustc = std::env::var_os("RUSTC").filter(|v| !v.is_empty())
        .unwrap_or_else(|| OsStr::new("rustc").to_os_string());
    let mut outer = Command::new(outer_rustc);
    outer.current_dir(repo).arg("-vV");
    let mut pinned = Command::new(&rustc);
    pinned.current_dir(repo).arg("-vV");
    let actual = text(&run(&outer, deadline, 15, "outer rustc identity").stdout);
    let expected = text(&run(&pinned, deadline, 15, "pinned rustc identity").stdout);
    assert_eq!(actual, expected);
    assert!(actual.lines().any(|line| line == "release: 1.100.0"));
    emit(actual.trim());
    (cargo, rustc)
}

fn write_file(root: &Path, relative: &str, source: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source.as_bytes()).unwrap();
}

fn source_copy(root: &Path, lib: &str, tests: &str, lib_hash: &str, tests_hash: &str, deadline: Instant) {
    fs::create_dir(root).unwrap();
    for (path, source, hash) in [
        ("src/lib.rs", lib, lib_hash),
        ("tests/float_laws.rs", tests, tests_hash),
        ("tests/every/mod.rs", EVERY, "e7d58684574a29bc8364357f010e0bfbfb6773ef"),
        ("Cargo.toml", MANIFEST, "c0074e73d770786b711abc03997a35587069c456"),
        (".cargo/config.toml", CONFIG, "22c7ce7f4172867149317b6977cd3bb1309c6fd5"),
        ("rust-toolchain.toml", TOOLCHAIN, "2108be49c425ea901848e68fd7e292daa7887c22"),
    ] {
        write_file(root, path, source);
        blob(&root.join(path), hash, deadline);
    }
}

fn nested_cargo(cargo: &Path, rustc: &Path, root: &Path) -> Command {
    let mut cmd = Command::new(cargo);
    cmd.current_dir(root).env("RUSTC", rustc)
        .env("CARGO_HOME", root.join("cargo-home"))
        .env("CARGO_TARGET_DIR", root.join("target"));
    cmd
}

fn build(cargo: &Path, rustc: &Path, root: &Path, label: &str, deadline: Instant) -> (PathBuf, String) {
    let mut lock = nested_cargo(cargo, rustc, root);
    lock.args(["generate-lockfile", "--offline"]);
    run(&lock, deadline, 30, "generate isolated dependency-free lock");
    let lockfile = fs::read_to_string(root.join("Cargo.lock")).unwrap();
    let lines: Vec<_> = lockfile.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    assert_eq!(lines, ["version = 4", "[[package]]", "name = "kikizake-convert"", "version = "0.0.0""],
        "standalone lock must have only this dependency-free crate");
    let mut cmd = nested_cargo(cargo, rustc, root);
    cmd.args(["test", "--locked", "--offline", "--release", "--test", "float_laws",
        "--no-run", "--message-format=json-render-diagnostics", "--color", "never", "-vv"]);
    let out = run(&cmd, deadline, 120, "build actual isolated production library and law binary");
    let json = root.join("build.json");
    fs::write(&json, out.stdout).unwrap();
    let verbose = root.join("build.stderr");
    fs::write(&verbose, out.stderr).unwrap();
    let mut parser = Command::new("python3");
    parser.arg("-c").arg(r#"
import json, shlex, sys
from pathlib import Path
messages = [json.loads(l) for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith("{")]
tests, libs = [], []
for m in messages:
    if m.get("reason") != "compiler-artifact":
        continue
    t, p = m["target"], m["profile"]
    if t["name"] not in ("kikizake_convert", "float_laws"):
        continue
    if p["opt_level"] != "3" or p["debug_assertions"] or p["overflow_checks"] or p["debuginfo"] not in (None, 0, "none"):
        raise SystemExit(f"unexpected effective release profile: {p}")
    if t["name"] == "float_laws" and p["test"] and m["executable"]:
        tests.append(m["executable"])
    elif t["name"] == "kikizake_convert" and not p["test"] and "lib" in t["kind"]:
        libs.append(m)
if len(tests) != 1 or len(libs) != 1:
    raise SystemExit(f"expected one library and one tested target, got {len(libs)}, {tests}")
flags = {}
for line in Path(sys.argv[2]).read_text().splitlines():
    marker = "Running " + chr(96)
    if marker not in line or "--crate-name" not in line:
        continue
    command = line.split(marker, 1)[1].rsplit(chr(96), 1)[0]
    argv = shlex.split(command)
    if "--crate-name" not in argv:
        continue
    at = argv.index("--crate-name")
    name = argv[at + 1]
    if name not in ("kikizake_convert", "float_laws"):
        continue
    first = next((a for a in argv[:at] if "=" not in a), None)
    if not first or Path(first).resolve() != Path(sys.argv[3]).resolve() or Path(argv[at-1]).resolve() != Path(sys.argv[3]).resolve():
        raise SystemExit(f"unexpected rustc or wrapper for {name}")
    args = argv[at + 2:]
    if any(a == "--target" or a.startswith("--target=") for a in args):
        raise SystemExit("unexpected explicit target")
    if "--edition=2021" not in args and not any(a == "--edition" and i+1 < len(args) and args[i+1] == "2021" for i, a in enumerate(args)):
        raise SystemExit("unexpected Rust edition")
    if ("--test" in args) != (name == "float_laws"):
        raise SystemExit(f"unexpected rustc test mode for {name}")
    cg, cfg = [], []
    for i, a in enumerate(args):
        if a == "-C":
            value = args[i+1]
        elif a.startswith("-C") and len(a) > 2:
            value = a[2:]
        else:
            value = None
        if value:
            key = value.split("=", 1)[0]
            if key in ("target-cpu", "target-feature", "incremental", "linker"):
                raise SystemExit(f"unexpected codegen override: {value}")
            if key not in ("metadata", "extra-filename"):
                cg.append(value)
        if a == "--cfg":
            cfg.append(args[i+1])
        elif a.startswith("--cfg="):
            cfg.append(a[6:])
    if "opt-level=3" not in cg or name in flags:
        raise SystemExit(f"missing release optimization or duplicate compile command: {name}: {cg}")
    flags[name] = {"codegen": sorted(cg), "cfg": sorted(cfg)}
if set(flags) != {"kikizake_convert", "float_laws"}:
    raise SystemExit(f"missing exact rustc commands: {flags}")
print(tests[0])
print(json.dumps(flags, sort_keys=True, separators=(",", ":")))
"#).arg(&json).arg(&verbose).arg(rustc).current_dir(root);
    let out = run(&parser, deadline, 15, "validate actual release profile and executable provenance");
    let parsed = text(&out.stdout);
    let mut lines = parsed.lines();
    let exe = PathBuf::from(lines.next().unwrap()).canonicalize().unwrap();
    let flags = lines.next().unwrap().to_owned();
    assert!(lines.next().is_none());
    assert!(exe.starts_with(root.join("target").canonicalize().unwrap()) && exe.is_file(),
        "executable escaped isolated target directory");
    emit(&format!("unorm_ab build={label} profile=release opt_level=3 debug_assertions=0 overflow_checks=0 flags={flags}"));
    (exe, flags)
}

fn exe_hash(exe: &Path, deadline: Instant) -> String {
    let mut cmd = Command::new("/usr/bin/sha256sum");
    cmd.arg(exe);
    let value = text(&run(&cmd, deadline, 15, "hash isolated executable").stdout);
    let hash = value.split_whitespace().next().unwrap().to_owned();
    assert!(hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()));
    hash
}

fn list(exe: &Path, root: &Path, expected: usize, added: bool, deadline: Instant) {
    let mut cmd = Command::new(exe);
    cmd.current_dir(root).arg("--list");
    let out = text(&run(&cmd, deadline, 15, "list exact existing laws").stdout);
    assert!(out.lines().any(|l| l == format!("{expected} tests, 0 benchmarks")));
    for law in TARGET_TESTS {
        assert!(out.lines().any(|l| l == format!("{law}: test")));
    }
    assert_eq!(out.lines().any(|l| l == "unorm_tiny_product_preserves_original_rounding: test"), added);
}

fn measure(exe: &Path, root: &Path, law: &str, arm: &str, repetition: usize, deadline: Instant) {
    let timing = root.join(format!("{law}-{arm}-{repetition}.time"));
    let mut cmd = Command::new("/usr/bin/time");
    cmd.current_dir(root).env("LC_ALL", "C")
        .arg("-o").arg(&timing).args(["-f", "%U %S %e"]).arg(exe)
        .args(["--exact", law, "--nocapture", "--test-threads=1"]);
    let out = text(&run(&cmd, deadline, 120, "full isolated UNORM law").stdout);
    let pass = format!("test {law} ... ok");
    assert_eq!(out.lines().filter(|l| *l == pass).count(), 1, "{out}");
    assert_eq!(out.lines().filter(|l| l.starts_with("test result: ok. 1 passed; 0 failed;")).count(), 1, "{out}");
    let times = fs::read_to_string(timing).unwrap();
    let fields: Vec<_> = times.split_whitespace().collect();
    assert_eq!(fields.len(), 3);
    assert!(fields.iter().all(|s| s.parse::<f64>().is_ok_and(|v| v.is_finite() && v >= 0.0)));
    emit(&format!("unorm_ab law={law} arm={arm} repetition={repetition} user_s={} system_s={} wall_s={} full_existing_law=1 passed=1",
        fields[0], fields[1], fields[2]));
}

#[test]
fn temporary_unorm_full_production_abba() {
    let deadline = Instant::now() + Duration::from_secs(15 * 60);
    assert_eq!(std::env::var("GITHUB_ACTIONS").unwrap(), "true");
    assert_eq!(std::env::var("GITHUB_REF").unwrap(), "refs/pull/1107/merge");
    assert_eq!(std::env::var("RUST_KEY").unwrap(), TOOLCHAIN_VERSION);
    clean_profile_env();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).canonicalize().unwrap();
    let repo = root.parent().unwrap().parent().unwrap();
    let mut git = Command::new("git");
    git.current_dir(repo).args(["rev-parse", "HEAD^1"]);
    assert_eq!(text(&run(&git, deadline, 15, "integrated base").stdout).trim(), BASE);
    let mut git = Command::new("git");
    git.current_dir(repo).args(["diff", "--name-only", "HEAD^1", "HEAD"]);
    let changed = text(&run(&git, deadline, 15, "check diagnostic scope").stdout);
    let mut files: Vec<_> = changed.lines().collect();
    files.sort();
    assert_eq!(files, ["crates/convert/src/lib.rs", "crates/convert/tests/float_laws.rs", "crates/convert/tests/unorm_ab.rs"]);
    for (path, hash) in [
        ("Cargo.toml", "3e4843fe71d89db99370cde7bf95e0e366b02876"),
        ("Cargo.lock", "a3f5ffab98ba8a1bfd9ae0856cb666031b2b6380"),
        ("rust-toolchain.toml", "2108be49c425ea901848e68fd7e292daa7887c22"),
        (".cargo/config.toml", "22c7ce7f4172867149317b6977cd3bb1309c6fd5"),
        (".github/workflows/test.yml", "52581a3537da188a443b0a89e57bd03b6c5489cd"),
        ("crates/convert/Cargo.toml", "c0074e73d770786b711abc03997a35587069c456"),
        ("crates/convert/src/lib.rs", "3b55f716b33312a98ce127f583551af3408898e2"),
        ("crates/convert/tests/float_laws.rs", "d54d3aed313ed938ae44ba036e76fe63c4b8ee5e"),
        ("crates/convert/tests/every/mod.rs", "e7d58684574a29bc8364357f010e0bfbfb6773ef"),
    ] {
        blob(&repo.join(path), hash, deadline);
    }
    let root_lock = fs::read_to_string(repo.join("Cargo.lock")).unwrap();
    assert!(root_lock.contains("[[package]]
name = "kikizake-convert"
version = "0.0.0"

[[package]]"));
    unexpected_config(&root, &repo.join(".cargo/config.toml"));
    let (cargo, rustc) = check_toolchain(repo, deadline);
    let temp = scratch();
    unexpected_config(&temp.0, &repo.join(".cargo/config.toml"));
    let base = temp.0.join("base");
    let next = temp.0.join("next");
    source_copy(&base, &old_lib(), &old_tests(), "4973209e6437f2d807d5d9a3226e063041874cee",
        "0169e7c9f20b9ca62dd87a47f98cf513161a77c2", deadline);
    source_copy(&next, NEXT_LIB, NEXT_TESTS, "3b55f716b33312a98ce127f583551af3408898e2",
        "d54d3aed313ed938ae44ba036e76fe63c4b8ee5e", deadline);
    let (old_exe, old_flags) = build(&cargo, &rustc, &base, "A", deadline);
    let (new_exe, new_flags) = build(&cargo, &rustc, &next, "B", deadline);
    assert_eq!(old_flags, new_flags, "actual codegen flags differ");
    assert_eq!(fs::read(base.join("Cargo.lock")).unwrap(), fs::read(next.join("Cargo.lock")).unwrap());
    let old_hash = exe_hash(&old_exe, deadline);
    let new_hash = exe_hash(&new_exe, deadline);
    assert_ne!(old_hash, new_hash, "old and new actual binaries must differ");
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    emit(&format!("unorm_ab workers={workers} order=ABBA base={BASE} old_binary={old_hash} next_binary={new_hash}"));
    list(&old_exe, &base, 16, false, deadline);
    list(&new_exe, &next, 17, true, deadline);
    let mut passed = 0;
    for law in TARGET_TESTS {
        for (i, (arm, exe, cwd)) in [("A", &old_exe, &base), ("B", &new_exe, &next),
                                     ("B", &new_exe, &next), ("A", &old_exe, &base)].into_iter().enumerate() {
            measure(exe, cwd, law, arm, i + 1, deadline);
            passed += 1;
        }
    }
    assert_eq!(passed, 8);
    fs::remove_dir_all(&temp.0).unwrap();
    emit("unorm_ab completed=8 cleanup=1");
}
