# Clauses

Windows' observed behavior is authoritative. A `doc` label records the source of a
model rule. Only a reproducible Windows result can settle a conflict with the documentation.
The [API ledger](../tools/api-ledger/README.md) counts observations independently of clause labels.

Each file lists one API family's behavior as numbered clauses, each with its status and where
it comes from (a Microsoft Learn page, or `(none)` when the documentation is silent):

* `doc`: the documentation says it; the model does it.
* `measured`: Windows' recorded answers showed it (the golden named); the model does it.
* `assumed`: the model does it but neither the documentation nor an answer settles it yet;
  the cases that reach it are compared with Windows and the clause becomes `measured` (or is
  corrected) when the answers agree.
* `open`: not modelled; a case that reaches it prints `unmodeled <id>` and is compared with
  Windows only, until an answer settles it.
* `excluded`: deliberately not asked (calls that read past Windows' own arrays and may crash
  it); no case needs to reach it.

The models name a clause each time they apply it (`spec::hit`), and `cargo test` checks that
every clause here is reached by some case of the suites, that the code names no clause missing
here, and prints the coverage (`cargo run -- spec`: each clause, its status, the cases that
reach it).

`spec/laws.txt` lists the laws (tests/) and the clauses each checks, `spec/learn.txt` where the cited
pages are, `spec/unresolved.txt` the clauses not settled yet (only shrinks). `cargo run -- trace`
prints, for every clause, the cases that reach it against Windows' answers (same, differ,
unmodeled, unanswered), its laws and what it lacks; `cargo run -- learn check` checks the clauses'
quotes against the pages (CONTRIBUTING.md, Evidence).

## Keeping Windows coverage

The Windows test compares every modeled answer with its recording. It also checks the
exact set of unanswered cases by suite, architecture and case name against
`tests/fixtures/unmodeled.tsv`. A new answer cannot offset the loss of another.
Run `cargo test --release --locked --test windows models_match_windows` without
`KIKIZAKE_SUITES` to write `target/unmodeled.tsv` on a mismatch. Review the diff
and remove resolved entries in the same change as the implementation. A filtered
run checks only the selected suites. CI compares the ledger with the base revision
and refuses new gaps for cases already recorded there.
