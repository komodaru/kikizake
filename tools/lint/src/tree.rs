//! A file's path in the repository.
/// A file's path relative to the repository, '/'-separated, as `git ls-files` prints it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rel(pub String);

impl Rel {
    pub fn new(s: &str) -> Rel {
        Rel(s.to_owned())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// tests/, benches/, *_tests.rs, tests.rs: free to cast, index and unwrap
    pub fn is_test_file(&self) -> bool {
        let s = self.as_str();
        s.starts_with("tests/") || s.starts_with("benches/") || s.contains("/tests/") || s.contains("/benches/") || s.ends_with("_tests.rs") || s.ends_with("_test.rs") || s == "tests.rs" || s == "test.rs" || s.ends_with("/tests.rs") || s.ends_with("/test.rs")
    }
}

impl std::fmt::Display for Rel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}


pub fn read(path: &std::path::Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Include new source files in a local check before they enter the index.
pub fn files(root: &std::path::Path) -> Result<Vec<String>, String> {
    let out = std::process::Command::new("git")
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .current_dir(root).output().map_err(|e| format!("git ls-files: {e}"))?;
    if !out.status.success() {
        return Err(format!("git ls-files: {}: {}", out.status, String::from_utf8_lossy(&out.stderr)));
    }
    let paths = String::from_utf8(out.stdout).map_err(|e| format!("git ls-files: {e}"))?;
    let files: Vec<_> = paths.split_terminator('\0').map(str::to_owned).collect();
    if files.is_empty() {
        return Err(format!("git ls-files: no files in {}", root.display()));
    }
    Ok(files)
}
