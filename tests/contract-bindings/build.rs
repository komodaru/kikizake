use std::env;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let output = format!("{}/bindings.rs", env::var("OUT_DIR").unwrap());
    let filters = [
        "Windows.Win32.Web.MsHtml",
        "Windows.Win32.Foundation",
        "Windows.Win32.Graphics.Dxgi.Common",
        "Windows.Win32.Graphics.Gdi",
        "Windows.Win32.System.Com",
        "Windows.Win32.System.Diagnostics.Debug.ActiveScript",
        "Windows.Win32.System.Ole",
        "Windows.Win32.UI.Input.Ime",
        "Windows.Win32.UI.WindowsAndMessaging",
    ];
    let mut args = vec!["--out", output.as_str(), "--implement", "--no-allow", "--filter"];
    args.extend(filters);
    let warnings = windows_bindgen::bindgen(args);
    if !warnings.is_empty() {
        println!("cargo:warning=windows-bindgen warnings: {warnings:?}");
    }
}
