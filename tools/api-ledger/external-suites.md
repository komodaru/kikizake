# External-suite adapters

This is an opt-in offline bridge for Masu's external test summaries, not a new
test engine and not evidence for the API ledger's Windows coverage floor.

## Reuse the existing producers

- [Masu's pinned Wine builder](https://github.com/a-kaibu/masu/blob/fdcb577c08502930f638ab27acda7671e7f71b63/tests/winetest/build.sh)
  builds the Windows test EXEs of Wine 11.20 through its existing hash-pinned
  release archive and DLL inventory, without vendoring the suite. The reviewed
  Wine 11.20 tag is `7298a818b79446bae153b8d5aa27235ab3703bf9`. Keep the
  upstream test runner and its license notices separate from Kikizake probes.
- [Masu's pinned ReactOS builder](https://github.com/a-kaibu/masu/blob/fdcb577c08502930f638ab27acda7671e7f71b63/tests/rostests/build.sh)
  builds ReactOS `303d27d62f801f1d27a056b9f296b9a5baead3a3` apitests with
  their own build, test headers, and required helper binaries/data. A ReactOS
  source location alone does not establish independent authorship; when possible
  record whether each case is independent, Wine-derived/shared, or unclassified.
- [The existing common runner](https://github.com/a-kaibu/masu/blob/fdcb577c08502930f638ab27acda7671e7f71b63/tests/winetest/run.py)
  lists cases, shards, runs with timeouts, interprets their summaries, and
  writes `results-<arch>.tsv`. Its ReactOS native path writes a **separate**
  Windows recording; Wine's current path does not supply a Windows oracle.
  Preserve its Windows-failure adoption policy rather than replacing it with
  an unconditional pass. Its archived Sake `expected-*.tsv` files are
  compatibility baselines, not native Windows evidence.
- Kikizake's [probe/winref comparison](../../probes/compare.py) and [API ledger
  rules](README.md#what-counts) continue to consume their native cases, goldens
  and traced calls. Reuse external tests too, but never silently convert their
  assertions, text, skips, or aggregate status to new coverage claims.

The test matrix follows the existing DLL inventories rather than a handpicked
progress-bar list. The pinned Masu configuration names 69 Wine modules and
31 ReactOS programs (including compiler/loader programs); inventories depend on
architecture and backend. Track the same groups for both providers where
available:

| Group | Examples |
| --- | --- |
| Core, loader, synchronization, CRT | ntdll, kernel32, kernelbase, apisets, compiler, pefile, msvcrt, ucrtbase |
| GUI, input, drawing and common controls | user32, user32_dynamic, gdi32, comctl32, imm32, uxtheme |
| Graphics and imaging | ddraw, d3d8/9/10/11, dxgi, d2d1, dwrite, GDI+, WIC, OpenGL |
| Audio, media and input | winmm, dsound, dinput, mmdevapi, mfplat, quartz |
| COM, shell, installer, networking and system integration | ole32, oleaut32, shell32, setupapi, advapi32, dnsapi, iphlpapi, ws2_32 |

These are inventory groups, not a grant to execute every case. Keep missing
module/architecture/fixture plans visible. Extra live automation would require
reviewed execution scopes (including child processes, network, GUI and test
fixtures), matching binaries and a sandbox. WIL could be a later integration
provider, not a Win32 oracle or prerequisite for this bridge.

## Offline report

Run `python3 tools/api-ledger/build.py external bundle.json` for all imported
modules, or add `--module user32` for the **whole DLL/EXE group**, including rows
that exist on only one side. These are extra commands; normal ledger generation,
its SDK denominator and Windows evidence floor are unchanged.

The JSON manifest schema:

- `schema: 1`, `suite: "winetest" | "rostests"`,
  `arch: "i386" | "x86_64"`.
- `upstream`: HTTPS repository, full Git `revision` and explicit `license`
  notice; optionally the pinned source `archive_sha256`. Wine tests retain their
  original LGPL notices; confirm each ReactOS test and helper license separately
  (the Masu builder lists GPL, LGPL and MIT). This bridge neither vendors nor
  distributes any upstream suite, binary, headers or helper resources.
- `runner`: HTTPS repository and full Git `revision` for the exporter.
- `native` and `target`: either null or an artifact record with a local relative
  `path`, `sha256`, `backend` (`native-windows` for native and `masu-sake`
  for target), and `kind` (`archived`, `recorded`, `synthetic`). Preserve
  `binary_sha256`, `os_build` and `toolchain` when known; older samples
  remain null rather than claiming coverage for a build. Headers must match the
  declared role, suite and architecture. Artifacts are size-bounded, hashed and
  read inside the bundle directory; no raw output or local paths are published.
  Synthetic observations cannot be paired with archived or recorded results.
- Optional per-artifact `details` map, keyed by the existing `dll:subtest` row.
  A producer can supply explicit `todo`/`skipped` counts, a typed `blocker`
  (kind `unsupported_runtime_api`, `fixture_dependency`, or `runner_error`
  with a short stable code), and `lineage` (`wine`, `wine-shared`,
  `reactos-independent`, or `unclassified`). These are recorded annotations
  from that producer, not guesses made by this TSV consumer.

The Masu TSV keeps status, executed count and failure count, but **drops** the
TODO/skipped fields from its input harness summaries and the exact assertion
identity. Unknown counts stay null, never zero. A zero-execution run is
skip-only only when that side explicitly recorded skips. Missing tests and
native failures stay visible; a `--list` failure is a runner issue, a timeout
or crash without a reliable diagnosis is incomplete, and a typed runtime or
fixture blocker stays distinct from either. The output does not gate on
external suite results or update any recording, and reads no raw diagnostics
from external tests.

Equal successful counts are aggregate agreement, not proved equal behavior.
An aggregate delta is likewise not confirmed divergence. A future producer
must export stable assertion/case observations and applicable provenance:
same tested inputs and upstream case identity, architecture/build/fixture
bytes, explicitly identified native Windows run and execution conditions,
and enough native repetitions to distinguish flakes. Only a difference on a
matched, completed assertion with that evidence deserves a behavioral verdict.
TODO/Wine expectations, skunkworks snapshots and compatibility baselines never
become a native golden by relabeling. This bridge deliberately returns
`assertion_divergence: not_evaluated_aggregate_only`.

Keep both independently authored tests and external tests even when they cover
the same behavior. Identify case identity by provider/revision/executable
group/subtest and retain distinct backend results and lineage. Mark shared
Wine-derived cases so two reports do not imply independent provenance.

`python3 -B tools/api-ledger/test_external.py` exercises both roles, deterministic
full-DLL reporting and rejected inputs with authored synthetic TSV fixtures;
it needs no Windows, upstream source download or suite binary.
