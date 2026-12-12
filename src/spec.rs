//! The clauses (spec/*.txt, spec/README.md): what each API does, numbered, with its status
//! and source. The models name each clause they apply (`hit`); a case that reaches an `open`
//! clause is unmodelled (Fail::Unmodeled(id)). The coverage of a run is the set of clauses hit.

use std::cell::RefCell;
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Clause {
    pub id: String,
    pub status: String,
    pub source: String,
    pub text: String,
    pub file: &'static str,
}

#[path = "clause_files.rs"]
mod files;
pub use files::{FILES, STATUSES};

pub fn clauses() -> Vec<Clause> {
    let mut v = Vec::new();
    for (file, text) in FILES {
        for (id, status, source, text) in files::rows(text) {
            v.push(Clause { id: id.into(), status: status.into(), source: source.into(), text: text.into(), file });
        }
    }
    v
}

/// a clause's name: only the constants of `clause` (made from spec/ by build.rs) are ones
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClauseId(&'static str);

/// an open or excluded clause's name: only the constants of `open` are ones
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpenId(&'static str);

impl ClauseId {
    pub fn as_str(self) -> &'static str {
        self.0
    }
}
impl OpenId {
    pub fn as_str(self) -> &'static str {
        self.0
    }
}
impl From<OpenId> for ClauseId {
    fn from(o: OpenId) -> ClauseId {
        ClauseId(o.0)
    }
}
impl std::fmt::Display for ClauseId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::fmt::Display for OpenId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

include!(concat!(env!("OUT_DIR"), "/clauses.rs"));

thread_local! {
    static HITS: RefCell<BTreeSet<&'static str>> = const { RefCell::new(BTreeSet::new()) };
}

/// the model applies clause `id`
pub fn hit(id: ClauseId) {
    let id = id.0;
    // (Kani's compiler cannot take the thread-local set; the proofs need no coverage)
    #[cfg(not(kani))]
    HITS.with(|h| h.borrow_mut().insert(id));
    #[cfg(kani)]
    let _ = id;
}

/// the clauses hit since the last call
pub fn take() -> BTreeSet<&'static str> {
    HITS.with(|h| std::mem::take(&mut *h.borrow_mut()))
}

/// every suite's cases through the models: clause -> the cases ("suite:case") that reach it
pub fn coverage() -> std::collections::BTreeMap<String, Vec<String>> {
    let mut m: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for (suite, generate) in crate::generators::GENERATORS {
        let input = generate();
        let cases = crate::case::parse_cases(&input);
        let mut reached = vec![BTreeSet::new(); cases.len()];
        for arch in crate::generators::architectures(&input) {
            crate::model::ModelContext::recorded(arch, "").evaluate(|| {
                take();
                for (ids, _) in reached.iter_mut().zip(crate::model::evaluate_cases(&cases)) {
                    ids.extend(take());
                }
            });
        }
        for (case, ids) in cases.iter().zip(reached) {
            for id in ids {
                m.entry(id.to_string()).or_default().push(format!("{suite}:{}", case.name));
            }
        }
    }
    m
}
