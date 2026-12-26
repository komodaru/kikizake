//! The fixed WIC API-surface smoke cases (runner/wicapi.c). The operations carry no varying
//! arguments: every case is one canonical invocation sequence, so the generator is a table.

use super::text::Write;

const OPS: &[&str] = &[
    "wapifactory",
    "wapiexports",
    "wapibitmap",
    "wapipalette",
    "wapistream",
    "wapicolor",
    "wapicomponent",
    "wapiformatinfo",
    "wapimetainfo",
    "wapimetadata",
    "wapimetablock",
    "wapimetaquery",
    "wapidecoder",
    "wapiencoder",
    "wapitransform",
    "wapidds",
    "wapijpeg",
    "wapifastpersist",
    "wapitoneplanar",
    "wapidisplay",
];

pub fn wicapi() -> String {
    let mut s = String::from("# kikizake suite wicapi: WIC API-surface smoke operations. runner/wicapi.c says what each line does.\n");
    for op in OPS {
        write!(s, "case {op}\n{op}\nend\n");
    }
    s
}
