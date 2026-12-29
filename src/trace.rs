//! Traceability: for every clause (spec/), the evidence that the suite checks it.
//!
//! * cases: the cases that reach it (the model calls `spec::hit`), per executor, each with what
//!   Windows answered: the model's lines equal Windows' (`same`), differ, the model has none
//!   (`unmodeled`), or Windows has not answered that case yet (`unanswered`);
//! * laws: the properties (tests/, listed in spec/laws.txt) written from the clause's text that
//!   hold of the model whatever Windows answers, each `exhaustive` (every input of its domain:
//!   a proof for that domain), `native` (a comparison on the recorded Windows cases, not a
//!   formal proof of the clause), or `pbt` (property-based, random inputs);
//! * documentation: the pages its source names (spec/learn.txt: page -> URL; `kikizake learn`
//!   fetches them and checks the quoted words and the identifiers the source names are there).
//!
//! `cargo test` (tests/spec.rs) holds every clause to the evidence its status claims;
//! `kikizake trace` prints the table and the gaps per API.

use std::collections::BTreeMap;
use std::path::Path;

use crate::spec::Clause;

#[derive(Clone, Debug, Default)]
pub struct Evidence {
    pub same: usize,
    pub differ: usize,
    pub unmodeled: usize,
    pub unanswered: usize,
    /// "suite-arch:case", the first few of each kind
    pub cases: Vec<String>,
    pub laws: Vec<Law>,
    /// for the unmodeled cases: the open clause each stopped at, how many
    pub blocked: BTreeMap<String, usize>,
}

impl Evidence {
    pub fn reached(&self) -> usize {
        self.same + self.differ + self.unmodeled + self.unanswered
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Law {
    /// tests/<file>.rs
    pub file: String,
    pub test: String,
    pub kind: String,
    pub clauses: Vec<String>,
    /// the finite input domain the enumeration covers, recorded after `|` in spec/laws.txt:
    /// the clause's own domain is the prose of its spec file, and the gap between the two is
    /// what a reader of the proof has to bridge — recording it here keeps the gap visible
    pub domain: Option<String>,
}

/// the kinds a law is registered with: `exhaustive` covers every input of its stated finite
/// domain (a proof there); `bitexact` replicates the implementation's floating-point arithmetic
/// bit for bit in an independent oracle over a lattice of inputs (strong differential evidence,
/// but the lattice samples the domain and the oracle can share the implementation's mistakes,
/// so it is never a proof); `native` compares the recorded Windows cases; `pbt` checks
/// properties on random inputs; `kani`, `tla` and `lean` are the proof kinds below
pub const LAW_KINDS: &[&str] = &["exhaustive", "bitexact", "native", "pbt", "kani", "tla", "lean"];

/// the kinds that prove a clause for its whole stated domain, not on samples: an exhaustive
/// law, a Kani harness, a TLA+ spec (to its MaxOps), a Lean theorem (spec/lean, its definitions
/// held equal to the model's functions by `kikizake lean`)
pub const FORMAL_KINDS: &[&str] = &["exhaustive", "kani", "tla", "lean"];

/// the clause files whose every settled clause (doc, measured) has a formal law
/// (FORMAL_KINDS). This includes every registered API.
pub const PROVEN_FILES: &[&str] = &{
    let mut names = [""; crate::spec::FILES.len()];
    let mut files = crate::spec::FILES;
    let mut slots = names.as_mut_slice();
    while let ([file, rest @ ..], [slot, tail @ ..]) = (files, slots) {
        *slot = file.0;
        files = rest;
        slots = tail;
    }
    names
};

/// How far a clause's formal laws reach the implementation (the models' Rust functions), kept
/// apart from whether the clause is proved of the specification: an exhaustive law, a Kani
/// harness and a TLA+ replay run the model's functions themselves (over their domain: `Every`);
/// a Lean theorem reaches them through its definitions' mirrors (lean::ledger). The best of a
/// clause's formal laws; None: no formal law.
pub fn implementation_reach(laws: &[Law], lean: &BTreeMap<String, crate::lean::ledger::Reach>) -> Option<crate::lean::ledger::Reach> {
    use crate::lean::ledger::Reach;
    laws.iter().filter(|l| FORMAL_KINDS.contains(&l.kind.as_str())).map(|l| if l.kind == "lean" { lean.get(&format!("{}::{}", l.file, l.test)).copied().unwrap_or(Reach::SpecOnly) } else { Reach::Every }).max()
}

pub const SAMPLED: &str = include_str!("../spec/sampled.txt");

/// spec/sampled.txt: the settled clauses of PROVEN_FILES proved of the specification whose
/// proof reaches the models only on samples or not at all (implementation_reach below
/// `Every`): `<clause> <sampled|spec-only>`
pub fn sampled() -> BTreeMap<String, String> {
    SAMPLED.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| l.split_once(' ')).map(|(c, r)| (c.trim().to_string(), r.trim().to_string())).collect()
}

/// what spec/sampled.txt should hold now: each settled clause of PROVEN_FILES with a formal
/// law whose best reach (implementation_reach) is below `Every`, the Lean files read from `root`
pub fn sampled_now(root: &Path) -> std::io::Result<BTreeMap<String, crate::lean::ledger::Reach>> {
    let lean = crate::lean::ledger::reaches(root)?;
    let mut by: BTreeMap<String, Vec<Law>> = BTreeMap::new();
    for l in laws() {
        for c in &l.clauses {
            by.entry(c.clone()).or_default().push(l.clone());
        }
    }
    let mut out = BTreeMap::new();
    for c in crate::spec::clauses() {
        if !PROVEN_FILES.contains(&c.file) || !["doc", "measured"].contains(&c.status.as_str()) {
            continue;
        }
        let r = by.get(&c.id).and_then(|ls| implementation_reach(ls, &lean));
        if let Some(r) = r.filter(|r| *r < crate::lean::ledger::Reach::Every) {
            out.insert(c.id, r);
        }
    }
    Ok(out)
}

/// spec/sampled.txt's text for `now` (its header kept)
pub fn sampled_text(now: &BTreeMap<String, crate::lean::ledger::Reach>) -> String {
    let mut s: String = SAMPLED.lines().take_while(|l| l.starts_with('#')).map(|l| format!("{l}\n")).collect();
    for (c, r) in now {
        s += &format!("{c} {}\n", r.name());
    }
    s
}

pub const UNPROVEN: &str = include_str!("../spec/unproven.txt");

/// spec/unproven.txt: the settled clauses of PROVEN_FILES no formal law proves yet
pub fn unproven() -> std::collections::BTreeSet<String> {
    UNPROVEN.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| l.trim().to_string()).collect()
}

pub const LAWS: &str = include_str!("../spec/laws.txt");
pub const LEARN: &str = include_str!("../spec/learn.txt");

/// spec/laws.txt: `<file>::<test> <kind> <clause> ...`, then `| <domain>` recording the finite
/// input domain an exhaustive law enumerates
pub fn laws() -> Vec<Law> {
    let mut v = Vec::new();
    for l in LAWS.lines() {
        if l.starts_with('#') || l.trim().is_empty() {
            continue;
        }
        let (line, domain) = match l.split_once(" | ") {
            Some((line, d)) => (line, Some(d.trim().to_string())),
            None => (l, None),
        };
        let t: Vec<&str> = line.split_whitespace().collect();
        let (file, test) = t[0].split_once("::").unwrap_or((t[0], ""));
        v.push(Law { file: file.into(), test: test.into(), kind: t.get(1).unwrap_or(&"").to_string(), clauses: t.iter().skip(2).map(|s| s.to_string()).collect(), domain });
    }
    v
}

/// spec/learn.txt: page name -> URL
pub fn learn() -> BTreeMap<String, String> {
    LEARN.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|l| l.split_once(" | ")).map(|(p, u)| (p.trim().to_string(), u.trim().to_string())).collect()
}

/// the page names a clause's source cites: comma separated, notes in parentheses dropped,
/// `(none)` and the like are none
pub fn pages(source: &str) -> Vec<String> {
    let mut s = String::new();
    let mut depth = 0;
    for ch in source.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if depth == 0 => s.push(ch),
            _ => {}
        }
    }
    let mut v: Vec<String> = Vec::new();
    for p in s.split([',', ';']) {
        // ("Page: section", "X::Method and the others")
        let p = p.split_once(": ").map_or(p, |(page, _)| page).trim().trim_end_matches(':').trim_end_matches(" and the others").trim();
        // (measured clauses name goldens and cases: no pages)
        if p.is_empty() || p.starts_with("runner/") || p == "SPEC.md" || p.starts_with("golden") || !p.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        // ("IFoo::GetA, GetB": GetB is IFoo::GetB)
        let iface = v.last().and_then(|l| l.split_once("::")).map(|(i, _)| i.to_string());
        match iface {
            Some(i) if !p.contains("::") && !p.contains(' ') && !p.contains('_') && p.contains(|c: char| c.is_ascii_lowercase()) && !(p.starts_with('I') && p[1..].starts_with(|c: char| c.is_ascii_uppercase())) && p.starts_with(|c: char| c.is_ascii_uppercase()) => v.push(format!("{i}::{p}")),
            _ => v.push(p.to_string()),
        }
    }
    v
}

/// the notes in parentheses of a source (what of the page it means)
pub fn notes(source: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut depth = 0;
    let mut cur = String::new();
    for ch in source.chars() {
        match ch {
            '(' => {
                depth += 1;
                if depth > 1 {
                    cur.push(ch)
                }
            }
            ')' => {
                depth -= 1;
                if depth == 0 {
                    v.push(std::mem::take(&mut cur));
                } else {
                    cur.push(ch)
                }
            }
            _ if depth > 0 => cur.push(ch),
            _ => {}
        }
    }
    v
}

/// the words of a doc clause that must be on its pages: what it quotes ("..."), and the constant
/// names (all capitals, with an underscore) its source's notes name
pub fn checkable(c: &Clause) -> Vec<String> {
    let mut v = Vec::new();
    // (only a doc clause says the page says it)
    if c.status != "doc" {
        return v;
    }
    for (i, q) in c.text.split('"').enumerate() {
        if i % 2 == 1 && q.len() > 3 {
            v.push(q.trim_end_matches(['.', ',']).trim_start_matches("...").trim().trim_end_matches("...").trim().to_string());
        }
    }
    for n in notes(&c.source) {
        for w in n.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_')) {
            if w.contains('_') && w.len() > 4 && w.chars().all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit() || ch == '_') {
                v.push(w.to_string());
            }
        }
    }
    v
}

/// a source that is no documentation at all: a doc clause must not have one
pub fn undocumented(source: &str) -> bool {
    let s = source.trim();
    s.is_empty() || s.starts_with("(none") || s.starts_with("(measured")
}

/// a source that is the executor's own contract (SPEC.md, runner/): not Windows' documentation,
/// so Windows' answers must agree with it
pub fn executor(source: &str) -> bool {
    let s = source.trim();
    s.starts_with("(the executor") || s.starts_with("runner/") || s.starts_with("SPEC.md")
}

/// Check source digests before treating recorded output as evidence.
pub fn verify_sources(dir: &Path, suites: &[&str]) -> std::io::Result<()> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("runner/golden.py");
    let check = std::process::Command::new("python3").arg(script).arg("verify").arg(dir).args(suites).output()?;
    check.status.success().ok_or_else(|| std::io::Error::other(String::from_utf8_lossy(&check.stderr).into_owned()))
}

/// one suite on one architecture: how the models' answers stand against Windows' recording
#[derive(Clone, Debug, Default)]
pub struct SuiteReport {
    pub suite: String,
    pub arch: u32,
    pub cases: usize,
    pub same: usize,
    pub differ: usize,
    pub unmodeled: usize,
    pub unanswered: usize,
}

/// one pass over every suite: the clauses' evidence and each suite's agreement with Windows
#[derive(Clone, Debug, Default)]
pub struct Scan {
    pub clauses: BTreeMap<String, Evidence>,
    pub suites: Vec<SuiteReport>,
}

/// every suite's cases, each executor, through the models and against Windows' answers in `dir`
pub fn scan(dir: &Path) -> std::io::Result<Scan> {
    verify_sources(dir, crate::generators::SUITES)?;
    let parts = crate::ordered_parallel::map(crate::generators::GENERATORS, |(s, generate)| {
        let mut m: BTreeMap<String, Evidence> = BTreeMap::new();
        let mut suites = Vec::new();
        let text = generate();
        let cases = crate::case::parse_cases(&text);
        for arch in crate::generators::architectures(&text) {
            let path = dir.join(format!("{s}-{arch}/stdout.txt"));
            let stdout = match std::fs::read_to_string(&path) {
                Ok(text) => text,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
                Err(e) => return Err(std::io::Error::new(e.kind(), format!("{}: {e}", path.display()))),
            };
            let reference = crate::case::parse_output(&stdout);
            let mut report = SuiteReport { suite: s.to_string(), arch, ..Default::default() };
            crate::model::ModelContext::recorded(arch, &stdout).evaluate(|| {
                crate::spec::take();
                for (i, (c, r, _)) in crate::model::evaluate_cases(&cases).enumerate() {
                    let hits = crate::spec::take();
                    let want = reference.cases.get(i).filter(|(name, _)| *name == c.name).map(|(_, lines)| lines);
                    let kind = match (&r, want) {
                        (_, None) => 3,
                        (Err(crate::model::Fail::Unmodeled(_) | crate::model::Fail::NoInput(_)), _) => 2,
                        (Ok(l), Some(w)) if l.len() == w.len() && l.iter().zip(w.iter()).all(|(a, b)| crate::compare::line_matches(Some(a.as_str()), Some(b.as_str()))) => 0,
                        _ => 1,
                    };
                    report.cases = report.cases.saturating_add(1);
                    match kind {
                        0 => report.same = report.same.saturating_add(1),
                        1 => report.differ = report.differ.saturating_add(1),
                        2 => report.unmodeled = report.unmodeled.saturating_add(1),
                        _ => report.unanswered = report.unanswered.saturating_add(1),
                    }
                    for id in hits {
                        let e = m.entry(id.to_string()).or_default();
                        match kind {
                            0 => e.same += 1,
                            1 => e.differ += 1,
                            2 => {
                                e.unmodeled += 1;
                                if let Err(crate::model::Fail::Unmodeled(why)) = &r && why.as_str() != id {
                                    *e.blocked.entry(why.to_string()).or_default() += 1;
                                }
                            }
                            _ => e.unanswered += 1,
                        }
                        if e.cases.len() < 3 {
                            e.cases.push(format!("{s}-{arch}:{}", c.name));
                        }
                    }
                }
            });
            if report.cases > 0 {
                suites.push(report);
            }
        }
        Ok::<_, std::io::Error>(Scan { clauses: m, suites })
    });
    let mut m: BTreeMap<String, Evidence> = BTreeMap::new();
    let mut suites = Vec::new();
    for part in parts {
        let part = part?;
        suites.extend(part.suites);
        for (id, evidence) in part.clauses {
            let e = m.entry(id).or_default();
            e.same = e.same.saturating_add(evidence.same);
            e.differ = e.differ.saturating_add(evidence.differ);
            e.unmodeled = e.unmodeled.saturating_add(evidence.unmodeled);
            e.unanswered = e.unanswered.saturating_add(evidence.unanswered);
            e.cases.extend(evidence.cases.into_iter().take(3usize.saturating_sub(e.cases.len())));
            for (why, count) in evidence.blocked {
                let dst = e.blocked.entry(why).or_default();
                *dst = dst.saturating_add(count);
            }
        }
    }
    for l in laws() {
        for id in &l.clauses {
            m.entry(id.clone()).or_default().laws.push(l.clone());
        }
    }
    Ok(Scan { clauses: m, suites })
}

/// every suite's cases, each executor, through the models and against Windows' answers in `dir`
pub fn trace(dir: &Path) -> std::io::Result<BTreeMap<String, Evidence>> {
    Ok(scan(dir)?.clauses)
}

fn blocked(e: &Evidence) -> String {
    if e.blocked.is_empty() {
        return String::new();
    }
    let b: Vec<String> = e.blocked.iter().map(|(k, n)| format!("{k} {n}")).collect();
    format!(" (its cases stop at {})", b.join(", "))
}

/// what a clause lacks for its status (empty: nothing)
pub fn gaps(c: &Clause, e: &Evidence, learn: &BTreeMap<String, String>) -> Vec<String> {
    let mut v = Vec::new();
    let st = c.status.as_str();
    if st == "excluded" {
        return v;
    }
    if e.reached() == 0 {
        v.push("no case reaches it".into());
    }
    if e.differ > 0 {
        v.push(format!("{} cases differ from Windows", e.differ));
    }
    match st {
        "doc" => {
            if undocumented(&c.source) {
                v.push(format!("doc, but its source {:?} is no documentation", c.source));
            }
            if executor(&c.source) {
                if e.same == 0 {
                    v.push(format!("the executor's own rule, but no case reaching it agrees with a Windows answer{}", blocked(e)));
                }
                return v;
            }
            for p in pages(&c.source) {
                if !learn.contains_key(&p) {
                    v.push(format!("page {p:?} not in spec/learn.txt"));
                }
            }
            if e.laws.is_empty() && e.same == 0 {
                v.push(format!("no law and no case Windows agrees with{}", blocked(e)));
            }
        }
        "measured" => {
            if e.same == 0 {
                v.push(format!("measured, but no case reaching it agrees with a Windows answer{}", blocked(e)));
            }
        }
        "assumed" if e.laws.is_empty() && e.same == 0 => {
            v.push(format!("no law and no case Windows agrees with{}", blocked(e)));
        }
        _ => {}
    }
    v
}

/// what Windows says of a clause's cases: one of them differs, they agree, or none was answered
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Windows {
    Differs,
    Agrees,
    Unanswered,
}

impl Windows {
    pub fn of(e: &Evidence) -> Windows {
        match (e.differ, e.same) {
            (1.., _) => Windows::Differs,
            (0, 1..) => Windows::Agrees,
            (0, 0) => Windows::Unanswered,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Windows::Differs => "differs",
            Windows::Agrees => "agrees",
            Windows::Unanswered => "-",
        }
    }
}

/// a clause's formal proofs of the specification, by kind (FORMAL_KINDS: a Lean theorem, an
/// exhaustive law, a Kani harness, a TLA+ law), apart from how far they reach the Rust models
/// (implementation_reach) and from what Windows says (Windows): the review of 84b05c8, 6
pub fn proofs(laws: &[Law]) -> String {
    let kinds: Vec<&str> = FORMAL_KINDS.iter().copied().filter(|k| laws.iter().any(|l| l.kind == *k)).collect();
    if kinds.is_empty() { "-".to_string() } else { kinds.join("+") }
}

/// one line per clause: id, status, its three kinds of evidence apart (the proofs of the
/// specification, how far they reach the Rust models, what Windows says), the cases' counts,
/// the laws, the gaps
pub fn table(dir: &Path) -> std::io::Result<String> {
    let t = trace(dir)?;
    let learn = learn();
    let lean = crate::lean::ledger::reaches(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    let mut s = String::from("# clause status proof impl windows | same differ unmodeled unanswered laws(exhaustive/other) | gaps
# proof: the formal laws proving the specification (lean, exhaustive, kani, tla; -: none)
# impl: best reach among the clause's laws (every: over the domain; sampled: a Lean theorem whose definitions the models match on samples; spec-only: of the specification alone; -: no formal law)
# windows: what the Windows answers say of the clause's cases (agrees, differs; -: none answered)
");
    #[derive(Default)]
    struct Summary {
        total: usize, doc: usize, measured: usize, assumed: usize, open: usize, excluded: usize,
        with_law: usize, gaps: usize, lean: usize,
        every: usize, sampled: usize, spec_only: usize, unproven: usize,
        agrees: usize, differs: usize,
    }
    let mut per: BTreeMap<&str, Summary> = BTreeMap::new();
    let none = Evidence::default();
    for c in crate::spec::clauses() {
        let e = t.get(&c.id).unwrap_or(&none);
        let ex = e.laws.iter().filter(|l| l.kind == "exhaustive").count();
        let g = gaps(&c, e, &learn);
        let reach = implementation_reach(&e.laws, &lean);
        let win = Windows::of(e);
        s += &format!("{:28} {:9} {:22} {:9} {:7} | {:6} {:3} {:5} {:5} {}/{} | {}\n", c.id, c.status, proofs(&e.laws), reach.map_or("-", |r| r.name()), win.name(), e.same, e.differ, e.unmodeled, e.unanswered, ex, e.laws.len() - ex, g.join("; "));
        let p = per.entry(c.file).or_default();
        p.total = p.total.saturating_add(1);
        let status = match c.status.as_str() {
            "doc" => &mut p.doc,
            "measured" => &mut p.measured,
            "assumed" => &mut p.assumed,
            "open" => &mut p.open,
            _ => &mut p.excluded,
        };
        *status = status.saturating_add(1);
        p.with_law = p.with_law.saturating_add(usize::from(!e.laws.is_empty()));
        p.gaps = p.gaps.saturating_add(usize::from(!g.is_empty()));
        p.lean = p.lean.saturating_add(usize::from(e.laws.iter().any(|l| l.kind == "lean")));
        if matches!(c.status.as_str(), "doc" | "measured") {
            use crate::lean::ledger::Reach;
            let bucket = match reach {
                Some(Reach::Every) => &mut p.every,
                Some(Reach::Sampled) => &mut p.sampled,
                Some(Reach::SpecOnly) => &mut p.spec_only,
                None => &mut p.unproven,
            };
            *bucket = bucket.saturating_add(1);
        }
        match win {
            Windows::Agrees => p.agrees = p.agrees.saturating_add(1),
            Windows::Differs => p.differs = p.differs.saturating_add(1),
            Windows::Unanswered => {}
        }
    }
    s += "# per API: clauses doc measured assumed open excluded with-a-law with-gaps | lean-proven | settled: impl-every impl-sampled spec-only unproven | windows-agrees windows-differs\n";
    for (f, p) in per {
        s += &format!("# {f:10} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} | {:4} | {:4} {:4} {:4} {:4} | {:4} {:4}\n",
            p.total, p.doc, p.measured, p.assumed, p.open, p.excluded, p.with_law, p.gaps,
            p.lean, p.every, p.sampled, p.spec_only, p.unproven, p.agrees, p.differs);
    }
    Ok(s)
}

/// a markdown table cell: pipes escaped, truncated so the row stays a row
fn cell(text: &str, width: usize) -> String {
    let text = text.replace('|', "\\|");
    let mut chars = text.chars();
    let short: String = chars.by_ref().take(width).collect();
    if text.chars().count() > width { format!("{short}…") } else { short }
}

/// The coverage dashboard, markdown for the CI step summary: one scan of every suite, then the
/// models' agreement with Windows' recordings, the specification's settlement per API, and the
/// clauses still open or assumed. `kikizake trace` keeps the per-clause detail; the ledger
/// (tools/api-ledger) the Win32 inventory's point of view.
pub fn coverage(dir: &Path) -> std::io::Result<String> {
    Ok(coverage_from_scan(&scan(dir)?))
}

/// Render the coverage dashboard from an already completed scan of the recordings.
pub fn coverage_from_scan(scan: &Scan) -> String {
    let mut s = String::from("# Coverage\n\n");

    // the models against Windows, per suite and architecture
    let answered: Vec<&SuiteReport> = scan.suites.iter().filter(|r| r.unanswered < r.cases).collect();
    let (mut cases, mut same) = (0usize, 0usize);
    for r in &answered {
        cases = cases.saturating_add(r.cases.saturating_sub(r.unanswered));
        same = same.saturating_add(r.same);
    }
    let perfect = answered.iter().filter(|r| r.differ == 0 && r.unmodeled == 0 && r.unanswered == 0).count();
    // (per mille, one decimal of a percent: near the hundred every case is a fraction of a fraction)
    let pct = |part: usize, whole: usize| {
        let t = part.saturating_mul(1000).checked_div(whole).unwrap_or(0);
        format!("{}.{}", t.checked_div(10).unwrap_or(0), t.checked_rem(10).unwrap_or(0))
    };
    s += &format!("## Models against Windows\n\n**{same} of {cases} cases ({}%) as Windows answered** across {} suite recordings, {perfect} of them without a single difference. (A case counts as Windows when every line matches the recording; the model's undefined byte `??` and its `oneof` alternatives match whatever Windows answered, the rule tests/windows.rs holds.)\n\n",
        pct(same, cases), answered.len());
    let mut imperfect: Vec<&SuiteReport> = answered.iter().copied().filter(|r| r.differ.saturating_add(r.unmodeled) > 0).collect();
    imperfect.sort_by_key(|r| std::cmp::Reverse(r.differ.saturating_add(r.unmodeled)));
    if !imperfect.is_empty() {
        s += "| suite | arch | cases | as Windows | differ | unmodeled |\n|---|---:|---:|---:|---:|---:|\n";
        for r in &imperfect {
            s += &format!("| {} | {} | {} | {} | {} | {} |\n", r.suite, r.arch, r.cases, r.same, r.differ, r.unmodeled);
        }
        s += "\n";
    }
    s += "<details><summary>every suite recording</summary>\n\n";
    s += "| suite | arch | cases | as Windows | differ | unmodeled | unanswered |\n|---|---:|---:|---:|---:|---:|---:|\n";
    for r in &scan.suites {
        s += &format!("| {} | {} | {} | {} | {} | {} | {} |\n", r.suite, r.arch, r.cases, r.same, r.differ, r.unmodeled, r.unanswered);
    }
    s += "\n</details>\n\n";

    // the clauses, per API file
    let clauses = crate::spec::clauses();
    let count = |status: &str| clauses.iter().filter(|c| c.status == status).count();
    let (doc, measured, assumed, open, excluded) = (count("doc"), count("measured"), count("assumed"), count("open"), count("excluded"));
    let total = clauses.len();
    let settled = doc.saturating_add(measured);
    s += &format!("## Specification clauses\n\n**{settled} of {total} settled ({}%)** — doc {doc}, measured {measured}; open {open}, assumed {assumed}, excluded {excluded}.\n\n",
        pct(settled, total));
    struct Per {
        total: usize, settled: usize, open: usize, assumed: usize, excluded: usize,
        agrees: usize, differs: usize, formal: usize, gaps: usize,
    }
    let learn = learn();
    let mut per: BTreeMap<&str, Per> = BTreeMap::new();
    let none = Evidence::default();
    for c in &clauses {
        let e = scan.clauses.get(&c.id).unwrap_or(&none);
        let p = per.entry(c.file).or_insert(Per { total: 0, settled: 0, open: 0, assumed: 0, excluded: 0, agrees: 0, differs: 0, formal: 0, gaps: 0 });
        p.total = p.total.saturating_add(1);
        p.gaps = p.gaps.saturating_add(usize::from(!gaps(c, e, &learn).is_empty()));
        if matches!(c.status.as_str(), "doc" | "measured") {
            p.settled = p.settled.saturating_add(1);
            if e.laws.iter().any(|l| FORMAL_KINDS.contains(&l.kind.as_str())) {
                p.formal = p.formal.saturating_add(1);
            }
        }
        if c.status == "open" { p.open = p.open.saturating_add(1); }
        if c.status == "assumed" { p.assumed = p.assumed.saturating_add(1); }
        if c.status == "excluded" { p.excluded = p.excluded.saturating_add(1); }
        match Windows::of(e) {
            Windows::Agrees => p.agrees = p.agrees.saturating_add(1),
            Windows::Differs => p.differs = p.differs.saturating_add(1),
            Windows::Unanswered => {}
        }
    }
    s += "| API | clauses | settled | open | assumed | excluded | Windows agrees | differs | formal law | gaps |\n|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n";
    for (f, p) in &per {
        s += &format!("| {f} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n", p.total, p.settled, p.open, p.assumed, p.excluded, p.agrees, p.differs, p.formal, p.gaps);
    }
    s += "\n";

    // what is not settled yet: the remaining wells
    let unresolved: Vec<&crate::spec::Clause> = clauses.iter().filter(|c| matches!(c.status.as_str(), "open" | "assumed")).collect();
    if !unresolved.is_empty() {
        s += "## Open and assumed clauses\n\n| clause | status | what it says |\n|---|---|---|\n";
        for c in unresolved {
            s += &format!("| {} | {} | {} |\n", c.id, c.status, cell(&c.text, 160));
        }
        s += "\n";
    }

    // the laws behind the settled clauses
    let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
    for l in laws() {
        let n = kinds.entry(l.kind.clone()).or_default();
        *n = n.saturating_add(1);
    }
    let kinds: Vec<String> = kinds.iter().map(|(k, n)| format!("{k} {n}")).collect();
    s += &format!("## Laws\n\n{} (spec/laws.txt); the proof kinds are the formal workflow's (Kani harnesses, TLA+ replays, Lean theorems).\n", kinds.join(", "));
    s
}
