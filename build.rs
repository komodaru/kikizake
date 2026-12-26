//! The clauses (spec/<api>.txt) as Rust constants, so a model can name only a clause that
//! exists (`clause::GDI_ROP3_TRUTH`), and `Fail::Unmodeled` only an open or excluded one
//! (`open::GDI_FMT_NEAREST`): a wrong name or status is a compile error, not a test failure.
#[path = "src/clause_files.rs"]
mod files;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=src/clause_files.rs");
    let (mut all, mut open, mut every) = (String::new(), String::new(), String::new());
    let mut seen = std::collections::BTreeMap::new();
    for &(name, text) in files::FILES {
        let f = format!("spec/{name}.txt");
        println!("cargo:rerun-if-changed={f}");
        for (id, status, source, body) in files::rows(text) {
            if !files::STATUSES.contains(&status) || source.trim().is_empty() || body.trim().is_empty() {
                return Err(format!("{f}: {id}: expected a known status, source and text, got status {status:?}").into());
            }
            if id.is_empty() || !id.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '.' || c == '_') {
                return Err(format!("{f}: clause id {id:?}").into());
            }
            let ident = id.replace('.', "_");
            let slot = seen.len();
            if let Some(other) = seen.insert(ident.clone(), id.to_string()) {
                return Err(format!("{f}: clause {id} and {other} make the same name {ident}").into());
            }
            all.push_str(&format!("    /// spec/{name}.txt ({status})\n    pub const {ident}: ClauseId = ClauseId(\"{id}\", {slot});\n"));
            every.push_str(&format!("{ident}, "));
            if status == "open" || status == "excluded" {
                open.push_str(&format!("    pub const {ident}: OpenId = OpenId(\"{id}\", {slot});\n"));
            }
        }
    }
    let out = format!("/// every clause, by name\npub mod clause {{\n    use super::ClauseId;\n{all}    /// all of them, in file order\n    pub const ALL: &[ClauseId] = &[{every}];\n}}\n/// the open and excluded clauses: what `Fail::Unmodeled` may name\npub mod open {{\n    use super::OpenId;\n{open}}}\n");
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR")?).join("clauses.rs"), out)?;
    Ok(())
}
