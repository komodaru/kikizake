use std::{env, path::PathBuf, process::Command};

pub fn run(mode: &str) -> Vec<String> {
    let [probe, dxil, dxcompiler] = ["KZ_DXC_PROBE", "KZ_DXIL", "KZ_DXCOMPILER"].map(|name| {
        let Some(path) = env::var_os(name) else {
            panic!("Missing {name}; run tools/ci/dxc_observe.py from the MSVC developer shell");
        };
        let path = PathBuf::from(path);
        assert!(path.is_absolute(), "Expected an absolute path for {name}");
        path
    });
    let output = match Command::new(probe).args([dxil, dxcompiler]).arg(mode).output() {
        Ok(output) => output,
        Err(error) => panic!("Native DXC test could not start: {error}"),
    };
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "Native DXC test {mode}: {}, {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.len() <= 1024);
    let mut rows: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(rows.pop().as_deref(), Some("done"));
    assert_eq!(rows.first(), Some(&format!("dxc test {}", usize::BITS)));
    rows.remove(0);
    rows
}
