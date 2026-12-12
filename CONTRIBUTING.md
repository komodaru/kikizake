# Adding an API or a suite

Each API is a handful of files of its own; the lists that name them have one line per entry,
so work on different APIs does not collide.

| what | where | listed in |
|---|---|---|
| executor module: its ops (`struct kz_op`), its reset | `runner/<api>.c` (`#include "core.h"`) | `runner/apis.h` (`API(<api>)`) |
| clauses | `spec/<api>.txt` | `src/clause_files.rs` `FILES` |
| model | `src/model/<api>.rs` (`impl Api`) | `src/model/mod.rs` `apis()` |
| generator | `src/generators/<api>.rs` | `src/generators/mod.rs` `GENERATORS` |
| case file | `cases/<suite>.txt` (`cargo run -- gen <suite> > cases/<suite>.txt`) | |
| Windows' answers | `golden/<suite>-<arch>/` (committed by the `windows` workflow) | |

## The executor

* One C program, `runner/main.c` plus every module, built per suite with the suite's cases
  compiled in (`runner/build.sh`). Output only through `out` / `out_hex` (core.h).
* Link only gdi32, user32, ole32, windowscodecs, uuid. Every other DLL is loaded with
  `LoadLibraryA` when a case first asks for it, and a missing one prints `<op> none`: the same
  exe must start on systems that lack an API (Wine, emulators, sake in a browser, x86-64 without
  Direct3D 8).
* Call COM through the C macros (`COBJMACROS`) or, where headers clash, through vtable
  indices (`runner/d3d9.c`'s Direct3D 8).
* A line the module cannot run as written sets `bad` ("bad line N"). Reset everything the
  case made in the module's reset (run after every case).
* GPU suites start with `# gpu` (hosts that run GPU programs elsewhere read browser.txt);
  `# x86 only` builds no x86-64 exe.
* Windows' runner has no GPU: Direct3D 9-12, Direct2D and DXGI run on WARP or the reference
  rasterizer there, OpenGL on Microsoft's GDI generic 1.1.

## Clauses and models

* Use Microsoft Learn to propose clauses (`doc`, with the page name) and design cases.
  Windows' reproducible behavior is the source of truth. If it disagrees with the docs,
  check the inputs, ABI and measurement, keep the Windows case and correct the model.
  Record environment-dependent results separately. Leave unsettled behavior `open`
  (`Fail::Unmodeled(open::<ID>)`) or, when a guess is worth checking, `assumed`.
* When extending Windows coverage, [check the API ledger](tools/api-ledger/README.md).
  A document, model or proof alone cannot establish a Windows observation.
* The model calls `spec::hit(clause::<ID>)` where it applies a clause (`GDI.ROP3.TRUTH` is
  `clause::GDI_ROP3_TRUTH`). build.rs makes the constants from spec/: a clause that does not
  exist, or an `Unmodeled` of a clause that is not `open` or `excluded`, does not compile, and a
  clause settled out of `open` breaks the build where a model still calls it open. Never pass
  clause names as strings. `cargo test` fails if a clause is never reached.
* Once Windows has answered (`golden/`), `cargo test` compares every modelled case. Settle each
  difference from the answers: correct the model, mark the clause `measured` with the golden
  named, and say how it was found (a table of every value, a fitted formula and on how many
  samples). Never widen `unmodeled` to hide a difference you can explain.
* A fitted approximation of an open clause answers only through `model::approx(open::X)?`:
  by default it is unmodeled, so every answer `cargo test` compares is one Windows gives.
  `KIKIZAKE_FITTED=1 cargo run -- model <suite>` makes the approximations answer too, to fit
  them against the goldens with `compare`.

## Evidence (spec/laws.txt, spec/learn.txt, spec/unresolved.txt)

Every clause has to show the evidence its status claims; `cargo test` (tests/spec.rs) checks it and
`cargo run -- trace` prints each clause's evidence and the gaps per API:

* `doc`: its source names pages that `spec/learn.txt` knows (`cargo run -- learn resolve` finds
  missing ones on Microsoft Learn; check the line by eye), and a law (below) or a case Windows
  agrees with checks it. What it quotes must be the page's words (`cargo run -- learn check`,
  also the weekly `learn` workflow).
* `measured`: a case that reaches it agrees with Windows' answer (a case that stops at an open
  clause compares nothing: give each description its own case).
* `assumed`: a law or a case Windows agrees with.
* `Fail::Unmodeled(open::<ID>)` names an `open` or `excluded` clause only (the compiler checks).
* Nothing is left unresolved: every `open`, `assumed` and `excluded` clause is listed in
  `spec/unresolved.txt`, and that list only shrinks. Settle a clause (model it from the
  documentation, fit it to Windows' answers) and take its line out; a new clause comes settled.
* A law (tests/) that checks a clause from its text, independent of Windows' answers, is listed in
  `spec/laws.txt` with the clauses it checks and its evidence kind. The kinds are distinct axes
  of assurance, not ranks of one scale:
  proofs (`exhaustive`: every input of its stated finite domain; `kani`: a proof in
  `src/proofs.rs`, `cargo kani`; `tla`: a TLA+ spec in `spec/tla`, see its README; `lean`)
  establish the clause for a stated domain; `bitexact` replicates the implementation's
  floating-point arithmetic bit for bit in an independent oracle over a lattice of inputs —
  strong differential evidence, especially for rounding-order mistakes, but the lattice only
  samples the domain and the oracle can repeat the implementation's mistake, so it is not a
  proof and never removes a formal gap; `native` compares the recorded Windows cases and `pbt`
  checks properties on random inputs, both useful differential evidence; and `cargo mutants`
  tests the evidence itself. Every Kani harness and TLA+ spec must be listed.
  The `formal` workflow runs both; `cargo test` cannot. A comparison restricted to the recorded
  Windows cases is useful differential evidence but belongs to the `native` kind; it is not a
  formal proof of the clause and does not remove a formal gap.
* Each suite name has one generator and one file. Use a unique case name per suite.
  The checked parser rejects lines longer than the executor's MAXTOK and duplicate names.
  Keep the architecture header consistent so that at least one executor can run the cases.
* Keep each test or proof on a single line in `spec/laws.txt` with all the clauses it checks.
  A Rust law must name an active test, including for unit tests beside private model code.
  Register Kani harnesses in model modules just as in `src/proofs.rs`.

The formal coverage check includes every API registered in `src/clause_files.rs`. For a
settled clause (`doc` or `measured`), register a law and its input domain in the
test or proof. Every settled clause now has a formal law. Adding a clause
without one fails the local specification tests, even if the gap list is edited.
Run `cargo run --release -- ledger --update` after changing a Lean mirror's reach.

Read the per-API table in `cargo run --release -- trace` by clause file. The four
settled columns sum to `doc + measured`. They describe the strongest registered
law for each clause. An exhaustive law covers its stated finite domain only.
For example, the Direct2D lattice triangle law covers all 62,500 ordered inputs
on its grid with both fill modes and closure choices. Self-intersections and
curves need separate evidence. Keep the domain next to the law, and check
that a new branch gets its own evidence even when the clause has an older law.

CI also compares unresolved entries and implementation reach with the base
revision. Every settled clause, including a new one, needs at least one law
that reaches the Rust implementation on its entire stated domain. Keep both
the unproven and sampled ledgers empty. A sampled Lean mirror can be paired
with an independent exhaustive test covering a specified finite domain.
Run `python3 -B tests/formal_gaps.py origin/main` to check this locally.

## Tests

`cargo test` (case files current, laws, clauses reached, models against Windows). Add laws
(`tests/laws.rs`: proptest, exhaustive over small domains) for what the documentation states as
properties, the fuzz target covers every parser and model through `model::run`, and
`cargo mutants` must find no surviving mutant in a new model.

For a local change, start with the relevant law binary (for example
`cargo test --locked --release --test laws_d2d`). Then run the following checks
before integration.

```sh
cargo check --locked --manifest-path fuzz/Cargo.toml --bins
cargo test --locked --release --workspace --no-fail-fast
cargo run --locked --release -p kikizake-lint
python3 -B tests/test_formal_gaps.py
python3 -B tests/golden.py
```

Run `cargo run --release -p kikizake-lint -- --cases` to check case blocks and generated files before
recording on Windows. The default lint command also runs this check.
Both also run the review guards (tools/lint/src/guards.rs, no baseline): no model reads the
generators (shared material goes to a neutral module such as src/dxbc.rs), no unreadable file or
directory is taken as an empty one, a type deriving Default has `new()` = `Self::default()`, a GDI
module calls GdiFlush before touching a DIB section's memory, and no D3D12 signal or wait has its
result thrown away.

## Windows' answers

Push to main: the `windows` workflow builds the executors, runs those whose sources changed
since their answer on windows-2025 and commits `golden/`. A suite's sources are its case file,
`runner/build.sh`, and the C sources and headers linked by that script. Each executor invokes
all registered reset functions. The source hash covers their modules and the registration in
`runner/apis.h`. Rust model changes can use the existing recordings. Run it by hand (workflow_dispatch,
`all`) to record everything again.
