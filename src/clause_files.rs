//! The clause registry shared by build.rs and the library.
macro_rules! file {
    ($name:literal) => {
        ($name, include_str!(concat!("../spec/", $name, ".txt")))
    };
}

/// every clause file, one line each
pub const FILES: &[(&str, &str)] = &[
    file!("gdi"),
    file!("d3d8"),
    file!("d3d9"),
    file!("d3d9draw"),
    file!("d3dx9"),
    file!("d3d11"),
    file!("wic"),
    file!("ddraw"),
    file!("dsound"),
    file!("dcomp"),
    file!("xaudio2"),
    file!("opengl"),
    file!("d3d7"),
    file!("gdiplus"),
    file!("dwrite"),
    file!("d3d12"),
    file!("dxgi"),
    file!("d3dres"),
    file!("d3dsync"),
    file!("gdiline"),
    file!("gdirgn"),
    file!("gdixform"),
    file!("gdipath"),
    file!("gditext"),
    file!("gdiblend"),
    file!("gdiddb"),
    file!("d2d"),
    file!("wicimage"),
    file!("wicapi"),
    file!("ntstr"),
    file!("ntcase"),
];

/// (excluded: deliberately not asked, e.g. calls that read past Windows' own arrays)
pub const STATUSES: &[&str] = &["doc", "measured", "assumed", "open", "excluded"];

/// Read a clause once for both the generated constants and runtime evidence.
pub fn rows(text: &str) -> impl Iterator<Item = (&str, &str, &str, &str)> {
    text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|line| {
        let mut parts = line.splitn(3, " | ");
        let head = parts.next().unwrap_or("");
        let (id, status) = head.split_once(' ').unwrap_or((head, ""));
        (id, status.trim(), parts.next().unwrap_or(""), parts.next().unwrap_or(""))
    })
}
