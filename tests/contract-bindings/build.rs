#[cfg(feature = "generated")]
use std::env;
#[cfg(feature = "generated")]
use std::fs;
#[cfg(feature = "generated")]
use std::io::Read;
#[cfg(feature = "generated")]
use std::path::{Path, PathBuf};

#[cfg(feature = "generated")]
use flate2::read::GzDecoder;

#[cfg(feature = "generated")]
fn decompress_metadata(out_dir: &Path) -> PathBuf {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let input_dir = manifest.join("metadata");
    let metadata_dir = out_dir.join("metadata");
    fs::create_dir_all(&metadata_dir).unwrap();
    for name in [
        "Windows.Win32.winmd",
        "Microsoft.Direct3D.D3D12.winmd",
        "Windows.winmd",
    ] {
        let compressed_name = format!("{name}.gz");
        let input = input_dir.join(&compressed_name);
        println!("cargo:rerun-if-changed={}", input.display());
        let compressed = fs::read(&input).unwrap();
        let mut bytes = Vec::new();
        GzDecoder::new(compressed.as_slice()).read_to_end(&mut bytes).unwrap();
        fs::write(metadata_dir.join(name), bytes).unwrap();
    }
    metadata_dir
}

#[cfg(feature = "generated")]
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=hard-filters.txt");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let metadata_dir = decompress_metadata(&out_dir);
    let output = out_dir.join("bindings.rs");
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let hard_filters = fs::read_to_string(manifest.join("hard-filters.txt")).unwrap();
    let mut filters = vec![
        "Windows.Win32.Web.MsHtml",
        "Windows.Win32.Foundation",
        "Windows.Win32.Graphics.Dxgi.Common",
        "Windows.Win32.Graphics.Gdi",
        "Windows.Win32.System.Com",
        "Windows.Win32.System.Diagnostics.Debug.ActiveScript",
        "Windows.Win32.System.Ole",
        "Windows.Win32.UI.Input.Ime",
        "Windows.Win32.UI.WindowsAndMessaging",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    filters.extend(hard_filters.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned));
    filters.sort();
    filters.dedup();
    let mut args = vec![
        "--in".to_owned(),
        metadata_dir.join("Windows.Win32.winmd").display().to_string(),
        metadata_dir.join("Microsoft.Direct3D.D3D12.winmd").display().to_string(),
        metadata_dir.join("Windows.winmd").display().to_string(),
        "--out".to_owned(),
        output.display().to_string(),
        "--implement".to_owned(),
        "--no-allow".to_owned(),
        "--no-comment".to_owned(),
        "--rustfmt".to_owned(),
        "max_width=1000".to_owned(),
        "--filter".to_owned(),
    ];
    args.extend(filters);
    let warnings = windows_bindgen::bindgen(args);
    if !warnings.is_empty() {
        panic!("windows-bindgen warnings: {warnings:?}");
    }
}

// The lightweight native test needs no generated COM bindings.
#[cfg(not(feature = "generated"))]
fn main() {}
