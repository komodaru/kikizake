#![cfg(windows)]

#[path = "support/dxc_probe.rs"]
mod dxc_probe;

#[test]
fn dxc_pdb_utils2_reads_compiler_metadata() {
    let rows = dxc_probe::run("pdb");
    let [object, legacy, metadata, unsupported, current] = rows.as_slice() else {
        panic!("Incomplete native PDB result");
    };
    assert_eq!(object, "shader object 1");
    assert_eq!(legacy, "pdb v1 1");
    assert_eq!(unsupported, "pdb v1 unsupported 80004001");
    assert_eq!(current, "pdb v2 1");
    let Some(counts) = metadata.strip_prefix("pdb v1 metadata ") else {
        panic!("Missing native legacy metadata");
    };
    let Ok(values) = counts.split_ascii_whitespace().map(str::parse::<u32>).collect::<Result<Vec<_>, _>>() else {
        panic!("Non-numeric legacy metadata");
    };
    let [flags, args, pairs, defines, major, _minor] = values.as_slice() else {
        panic!("Incomplete native legacy metadata");
    };
    assert!([flags, args, pairs, defines].into_iter().all(|count| (1..=64).contains(count)));
    assert!(*major > 0);
}
