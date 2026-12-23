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

impl Clause {
    /// The same coverage row for CLI output and the CI summary.
    pub fn coverage_line(&self, count: usize) -> String {
        format!("{:24} {:9} {:5}  {}", self.id, self.status, count, self.text)
    }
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
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClauseId(&'static str, usize);

/// an open or excluded clause's name: only the constants of `open` are ones
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpenId(&'static str, usize);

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
        ClauseId(o.0, o.1)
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

// Keep the previous public debug representation; numeric slots are internal.
impl std::fmt::Debug for ClauseId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_tuple("ClauseId").field(&self.0).finish()
    }
}
impl std::fmt::Debug for OpenId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_tuple("OpenId").field(&self.0).finish()
    }
}

include!(concat!(env!("OUT_DIR"), "/clauses.rs"));

/// Record each distinct generated clause once. A direct slot check avoids
/// searching a tree of strings on every model operation; take still returns
/// the same ordered set of names.
struct Hits {
    seen: [bool; clause::ALL.len()],
    pending: Vec<ClauseId>,
}

impl Hits {
    const fn new() -> Self {
        Self { seen: [false; clause::ALL.len()], pending: Vec::new() }
    }

    #[inline]
    fn insert(&mut self, id: ClauseId) {
        // The generated slot is always present. Even an unexpected slot must
        // not lose evidence: it takes the fallback path and is deduplicated
        // when the ordered set is returned.
        if let Some(seen) = self.seen.get_mut(id.1) {
            if *seen {
                return;
            }
            *seen = true;
        }
        self.pending.push(id);
    }

    fn take(&mut self) -> BTreeSet<&'static str> {
        let seen = &mut self.seen;
        self.pending.drain(..).map(|id| {
            if let Some(slot) = seen.get_mut(id.1) {
                *slot = false;
            }
            id.as_str()
        }).collect()
    }
}

thread_local! {
    static HITS: RefCell<Hits> = const { RefCell::new(Hits::new()) };
}

/// the model applies clause `id`
#[inline]
pub fn hit(id: ClauseId) {
    // (Kani's compiler cannot take the thread-local set; the proofs need no coverage)
    #[cfg(not(kani))]
    HITS.with(|h| h.borrow_mut().insert(id));
    #[cfg(kani)]
    let _ = id;
}

/// the clauses hit since the last call
pub fn take() -> BTreeSet<&'static str> {
    HITS.with(|h| h.borrow_mut().take())
}

/// every suite's cases through the models: clause -> the cases ("suite:case") that reach it
pub fn coverage() -> std::collections::BTreeMap<String, Vec<String>> {
    let parts = crate::ordered_parallel::map(crate::generators::GENERATORS, |(suite, generate)| {
        let mut m: std::collections::BTreeMap<String, Vec<String>> = Default::default();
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
        m
    });
    let mut m: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for part in parts {
        for (id, cases) in part {
            m.entry(id).or_default().extend(cases);
        }
    }
    m
}

#[cfg(test)]
mod hit_tests {
    use super::*;

    #[test]
    fn generated_slots_and_ordered_coverage() {
        let _ = take();
        for (slot, &id) in clause::ALL.iter().enumerate() {
            assert_eq!(id.1, slot);
            hit(id);
            hit(id);
        }
        let want: BTreeSet<_> = clause::ALL.iter().map(|id| id.as_str()).collect();
        assert_eq!(take(), want);
        assert!(take().is_empty());
        assert_eq!(ClauseId::from(open::GDI_FMT_NEAREST), clause::GDI_FMT_NEAREST);
        hit(ClauseId::from(open::GDI_FMT_NEAREST));
        hit(clause::GDI_FMT_NEAREST);
        assert_eq!(take(), BTreeSet::from([clause::GDI_FMT_NEAREST.as_str()]));
        for &id in clause::ALL.iter().rev() {
            hit(id);
        }
        assert_eq!(take(), want);
    }

    #[test]
    fn coverage_is_thread_local_and_resets_membership() {
        let _ = take();
        let id = clause::ALL.first().copied().unwrap();
        hit(id);
        std::thread::scope(|scope| {
            scope.spawn(move || {
                assert!(take().is_empty());
                hit(id);
                hit(id);
                assert_eq!(take(), BTreeSet::from([id.as_str()]));
            }).join().unwrap();
        });
        assert_eq!(take(), BTreeSet::from([id.as_str()]));
        hit(id);
        assert_eq!(take(), BTreeSet::from([id.as_str()]));
    }
}
