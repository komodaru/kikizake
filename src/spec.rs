//! The clauses (spec/*.txt, spec/README.md): what each API does, numbered, with its status
//! and source. The models name each clause they apply (`hit`); a case that reaches an `open`
//! clause is unmodelled (Fail::Unmodeled(id)). The coverage of a run is the set of clauses hit.

use std::cell::{Cell, RefCell};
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
/// searching a tree of strings on every model operation. Only the first hit
/// borrows the pending list; take still returns the same ordered set of names.
struct Hits {
    seen: [Cell<bool>; clause::ALL.len()],
    pending: RefCell<Vec<ClauseId>>,
}

impl Hits {
    const fn new() -> Self {
        Self { seen: [const { Cell::new(false) }; clause::ALL.len()], pending: RefCell::new(Vec::new()) }
    }

    #[inline]
    fn insert(&self, id: ClauseId) {
        // The generated slot is always present. Even an unexpected slot must
        // not lose evidence: it takes the fallback path and is deduplicated
        // when the ordered set is returned.
        if let Some(seen) = self.seen.get(id.1) {
            if seen.get() {
                return;
            }
            seen.set(true);
        }
        self.pending.borrow_mut().push(id);
    }

    fn take(&self) -> BTreeSet<&'static str> {
        let seen = &self.seen;
        self.pending.borrow_mut().drain(..).map(|id| {
            if let Some(slot) = seen.get(id.1) {
                slot.set(false);
            }
            id.as_str()
        }).collect()
    }
}

thread_local! {
    static HITS: Hits = const { Hits::new() };
}

/// the model applies clause `id`
#[inline]
pub fn hit(id: ClauseId) {
    // (Kani's compiler cannot take the thread-local set; the proofs need no coverage)
    #[cfg(not(kani))]
    HITS.with(|h| h.insert(id));
    #[cfg(kani)]
    let _ = id;
}

/// the clauses hit since the last call
pub fn take() -> BTreeSet<&'static str> {
    HITS.with(Hits::take)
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
    fn recursive_hits_and_fallback_match_an_ordered_reference() {
        fn visit(depth: usize, seed: usize, expected: &mut BTreeSet<&'static str>) {
            let known = clause::ALL[(seed * 17 + depth) % clause::ALL.len()];
            let unknown = ClauseId("test-only fallback", usize::MAX);
            let alias = ClauseId(known.as_str(), clause::ALL.len());
            for id in [known, unknown, alias, known, unknown] {
                hit(id);
                expected.insert(id.as_str());
            }
            if depth != 0 {
                visit(depth - 1, seed + 1, expected);
            }
            // Include resets while an outer call is still on the stack.
            if depth % 5 == 0 {
                assert_eq!(take(), std::mem::take(expected));
                assert!(take().is_empty());
            }
            hit(known);
            expected.insert(known.as_str());
        }
        let _ = take();
        for seed in 0..32 {
            let mut expected = BTreeSet::new();
            visit(32, seed, &mut expected);
            assert_eq!(take(), expected);
            assert!(take().is_empty());
        }
    }

    #[test]
    fn concurrent_threads_have_independent_repeated_resets_and_exit() {
        const WORKERS: usize = 8;
        const FALLBACK: [&str; WORKERS] = [
            "test-fallback-0", "test-fallback-1", "test-fallback-2", "test-fallback-3",
            "test-fallback-4", "test-fallback-5", "test-fallback-6", "test-fallback-7",
        ];
        let _ = take();
        let parent = clause::ALL.last().copied().unwrap();
        hit(parent);
        let barrier = std::sync::Barrier::new(WORKERS + 1);
        std::thread::scope(|scope| {
            let mut threads = Vec::new();
            for (worker, &name) in FALLBACK.iter().enumerate() {
                let barrier = &barrier;
                threads.push(scope.spawn(move || {
                    barrier.wait();
                    assert!(take().is_empty());
                    let fallback = ClauseId(name, usize::MAX);
                    let mut expected: BTreeSet<_> = clause::ALL.iter().skip(worker)
                        .step_by(WORKERS).map(|id| id.as_str()).collect();
                    expected.insert(name);
                    for _ in 0..128 {
                        for &id in clause::ALL.iter().skip(worker).step_by(WORKERS) {
                            hit(id);
                            hit(id);
                        }
                        hit(fallback);
                        hit(fallback);
                        assert_eq!(take(), expected);
                        assert!(take().is_empty());
                    }
                    // Deliberately leave pending evidence to be dropped at thread exit.
                    hit(fallback);
                }));
            }
            barrier.wait();
            assert_eq!(take(), BTreeSet::from([parent.as_str()]));
            for thread in threads {
                thread.join().unwrap();
            }
        });
        assert!(take().is_empty());
        std::thread::spawn(|| assert!(take().is_empty())).join().unwrap();
    }

    #[test]
    fn pending_trace_survives_unwind_and_can_be_reset() {
        let _ = take();
        let known = clause::ALL.first().copied().unwrap();
        let unknown = ClauseId("test-fallback-unwind", usize::MAX);
        assert!(std::panic::catch_unwind(|| {
            hit(known);
            hit(unknown);
            panic!("test-only unwind");
        }).is_err());
        assert_eq!(take(), BTreeSet::from([known.as_str(), unknown.as_str()]));
        assert!(take().is_empty());
        hit(known);
        assert_eq!(take(), BTreeSet::from([known.as_str()]));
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
