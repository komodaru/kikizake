# Windows API ledger

The [test workflow](../../.github/workflows/test.yml) publishes the `windows-api-ledger`
artifact for each tested revision. Extract it and open `index.html` in a browser.
Search by API, DLL or interface. Click a name for links to the exact revision's case,
Windows output and runner code. The index works offline. Evidence links open GitHub.

`issue-dashboard.html` is the compact, static view for Issue Artifacts. It validates
catalog and observed counts against the generated CSV and summary, then shows
separate Windows observation and test-source presence for every catalog family
and namespace. It links to the same CI run for the full offline ledger. This
file is generated in the existing read-only api-ledger job. After the test
workflow's ledger, Windows, model-test and D3D12 barrier jobs succeed, the small
`api-dashboard-publish` job on trusted `main` updates
[Issue #676 artifact 1](https://github.com/komodaru/kikizake/issues/676/artifacts/1)
with the compact report from that same run. PRs cannot publish; no additional
native build runs. Pending publishers queue rather than replacing each other. The
publisher checks that the report belongs to current main's history, compares its
revision with the revision already embedded in the artifact, and writes only when
the new report is the same revision or a descendant. A busy main can therefore
publish the newest verified report instead of starving behind an exact-current
check, while a late older report cannot evict a newer one. The publisher checks
the artifact's identity, skips identical reports, and verifies the response and
readback. It uses job-local `issues: write` and never creates or deletes
artifacts; a publication failure does not fabricate an updated report.

For aggregate Wine/ReactOS result reuse, see [external-suite reports](external-suites.md).
That opt-in inventory never contributes to the Windows coverage floor below.

## What counts

Use **reproducible Windows behavior** to settle disagreements. Recheck the inputs, ABI,
runner and environment first. Keep the case and its Windows result, then fix the model.
Preserve distinct results by architecture and record OS build, driver, locale or font
differences when relevant. Never regenerate Windows answers from model output.
Documentation suggests inputs and hypotheses. A law or bit-exact proof establishes a
property of its subject under its assumptions. Neither alone counts as a Windows observation.

The denominator comes from the [Microsoft Win32Metadata package](https://www.nuget.org/packages/Microsoft.Windows.SDK.Win32Metadata)
pinned by [version and SHA-256](metadata.json). It covers public imports and declared
interface methods in Windows.Win32.winmd and Microsoft.Direct3D.D3D12.winmd.
We count each namespace, declaring type and name once. A/W variants are separate.
Inherited methods count on their declaring interface. The definitions column retains
the multiplicity of overloads and other repeated definitions. The inventory has limits,
including legacy Direct3D, private exports, macros and APIs outside this SDK metadata.

| Index status | Meaning |
|---|---|
| 実機結果あり | At least one attributed Windows result, including observed failures and setup calls |
| 記録要確認 | Only partial or repeat observations |
| 呼び出し候補 | A call or function pointer in runner sources |
| 動的参照候補 | A candidate dynamic lookup |
| 未着手候補 | No match yet, including possible gaps in name resolution |

Only the first row contributes to Windows coverage. This is a lower bound on the
names exercised. It does not establish complete behavior, model agreement or proof
coverage. Static matching skips runner/main.c, may include inactive branches and
can miss computed names or vtable slots. The existing model and formal tests run separately.

The separate **test-presence inventory** in `api-tests.csv` is not a result ledger.
Its case entries come from reviewed API symbols in `windows.RULES`; its native
integration entries come from the explicit source-to-API registry in `build.py`.
Presence means only that a reviewed case rule or registered test source names an API.
It does not mean a test passed, ran on Windows, produced an observation, or established
correctness. Test presence never changes the Windows status, observed count or
`observed.txt` floor. Case-rule symbols missing from the pinned metadata catalog are
retained in the CSV as unresolved entries and are not counted as catalog API names.

* `same` uses a returned call from a Windows shirusu case whose output matched the
  plain run. Case-level `truncated`, `repeated` and `differ` records remain visible separately:
  a `differ` case is one whose output matched neither the plain run nor any repeat
  capture (Windows genuinely varies there, as in the 8-bit gradient dithering), so its
  calls are partial evidence only and never count toward coverage.
  The recorder revision, source hash, case hash and case order must match. See
  [the recorder checks](../../tests/calls.rs) for argument and cross-architecture tests.
* `golden` pairs a command and distinctive result in the same Windows case using
  [reviewed bindings](windows.py). An example is a Direct2D rotate command and its
  output matrix. Source hashes cover the case file and linked runner sources.
  Changing a bound module requires reviewing those bindings and updating its
  `REVIEWED` digest in [build.py](build.py). A bad case cannot establish coverage.
  Clean goldens still require exit status 0, every input case in order and the final
  `done` marker. The explicit `EXPECTED_CRASHES` allowlist in [windows.py](windows.py)
  permits only the measured D3D10, D3D11 and D3DX9 suite/architecture pairs pinned there, with source
   hashes, exit statuses, final output-case names and any exact unrun input suffix.
   Their golden output must be the source-case prefix through the allowlisted crash
   case and contain no `done`; that case is excluded in full from golden bindings and
   call evidence. Unrun suffix cases are never evidence. Any unlisted crash or
   mismatch fails validation.
* `golden/probes` can back reviewed probe bindings in [probe_rules.py](probe_rules.py).
  A probe recording is evidence only when its source hash matches the probe inputs and
  the probe exits 0. Every bound symbol must occur as a call in the probe source, and
  its output label is a whole-line match. A probe has no case structure, so it is one
  behavioral case in the depth count even when it measures several operations.
  Marker probes listed there print lines of the form `api <symbol> <hresult>` beside
  the measured call. Each marker must resolve to one catalog API, and its `MEASURE`
  line must both name and call the same symbol; malformed or uncalled markers fail
  validation. Architecture
  differences are still recordings: a marker absent from one architecture simply has
  no evidence there.

## Regenerate and extend

From the repository root, use PowerShell 7, Git and Python 3.12 or later.
The input tree comes from `HEAD` so evidence links identify committed bytes.

```powershell
./tools/api-ledger/export.ps1
python -B tools/api-ledger/build.py --metadata target/win32.tsv
python -B tools/api-ledger/test_ledger.py
```

For offline use, pass `-Package <path-to-nupkg>` to the export step.
The package hash is checked in both modes. The exporter reads metadata without loading
package binaries. The report goes to `target/api-ledger/`.

* `windows-api.csv` includes every inventory name. `unmapped.csv` keeps unresolved
  candidates separate. `coverage.csv` and `summary.json` group results by family,
  namespace and kind. These groups overlap.
* `windows-evidence.csv` lists one example per API, architecture and evidence kind.
  Occurrences count calls for traces and matched cases for golden bindings; cases count
  the distinct cases behind them — the behavioral depth, reported per API as x86_cases and
  x64_cases in `windows-api.csv` and as a distribution in the summary. The observation rate
  and the behavioral depth are separate measurements: a name observed once has the same
  weight in the rate as one exercised by hundreds of distinct inputs.
  `windows-inputs.csv` identifies inputs by hash and records total source cases,
  output cases, eligible complete cases, exit status, the excluded crash case and
  any input cases not reached after that crash.
* `api-tests.csv` is the separate test-presence inventory. Case entries identify the
  suite, reviewed rule/test label and selector from `windows.RULES`. Native entries map
  each registered API call to its test source and test name; each is resolved uniquely
  against the pinned catalog. Explicit source/header spelling aliases are listed in
  `NATIVE_API_ALIASES` in `build.py`; for example, `IDxcUtils_GetBlobAsUtf16` resolves
  to the catalog declaration `IDxcUtils.GetBlobAsWide`, and the DXC PDB test's
  `IDxcBlobWide` string methods resolve to the catalog's `IDxcBlobUtf16` methods.
  Aliases preserve source names and do not add catalog APIs. The offline index has a
  separate test-presence column and filter; an API's detail view lists registered
  test labels and links source files when they are present in the report commit.
  `summary.md` and `summary.json` report resolved catalog API names, case-rule
  entries/suites, and native API names/source/entry counts. Ledger tests require every
  `tests/windows_*_api.rs` file to be registered. The legacy DXC and advanced FXC
  mappings include only methods actually called by those tests. These are
  test-presence counts, not passing-test results, Windows observations or correctness
  claims.
* Extend the [recorded suites](../../spec/calls-suites.txt) or add a binding in
  `windows.py` backed by a Windows case. Confirm the result and review the diff
  between `target/api-ledger/observed.txt` and [observed.txt](observed.txt).
  Commit newly confirmed API and architecture pairs to protect them. Losing a
  protected pair fails the job even if the overall count grows. Investigate missing
  observations before changing the baseline. Review denominator changes separately
  when updating the metadata pin.

## x86 measurement queue

The existing ledger job writes `unobserved-x86.csv`. Each ID lacks a `same` trace
or an attributed `golden` result for x86 in this ledger revision. `status` is
the catalog-wide label, `registered` is membership in `api-tests.csv`, and
`runner` is a source candidate. A registered API can have no runner match.
Check independent recordings before scheduling a new capture.

### Supplemental archive audit

After exporting the pinned metadata, run the following from the repository root.

```powershell
python -B tools/api-ledger/supplement.py
python -B tools/api-ledger/test_legacy.py
python -B tools/api-ledger/test_legacy_view.py
python -B tools/api-ledger/test_directwrite_archive.py
python -B tools/api-ledger/test_dx_windows_archive.py
```

The optional command reads committed inputs from HEAD. Use `--source-dir DIR`
to supply the four declaration files listed in `legacy.PINS` offline. The same
SHA-256 checks apply in either mode. No Windows program is run. Inspect
`target/supplement-x86/commit.txt` before comparing reports.

**Local legacy API search**

After generating the supplemental CSVs, run
`python -B tools/api-ledger/legacy_view.py` and open
`target/supplement-x86/legacy.html`. To view another saved report, pass the
directory containing the three `legacy-*.csv` files and `commit.txt` as the
argument. Keep all four files from the same run together. The viewer checks
their structure and cross-references. It relies on the original archive audit
for the source and recording checks.

Choose a scope, search API, interface or case names, and filter declarations
and x86 observations independently. Each link opens its sample at the recorded
commit on GitHub. The declaration example and the observation can come from
different cases. A recorded error is an observation. Unknown results remain
unclassified. The local page works offline except for the GitHub links and
does not change the WinMD dashboard or coverage totals.

**CSV contents**

* `explicit-cases.csv` includes complete cases with an explicit call expectation
  or reviewed opcode. `unresolved-cases.csv` retains ambiguous and unknown symbols.
  These are input declarations, independent of the test registration counts.
* `legacy-test-presence.csv` covers DirectDraw, Direct3D through 7, desktop GL
  through 1.1 and core WGL. `legacy-windows-inputs.csv` records source and exit
  verification. `legacy-windows-evidence.csv` links attributable case results.
  The catalogs overlap WinMD. Do not add their denominators.
* `directwrite-windows-evidence.csv` and `dx-windows-evidence.csv` require reviewed
  source and output hashes and exit zero. Changed captures need review. An error
  result only establishes that outcome. WARP enumeration identifies the adapter
  for that query alone. A default-device call leaves the adapter unidentified.

The supplemental files stay outside the protected observation floor and CI
dashboard. They can overlap existing results and leave other recordings unclassified.

## Standalone Direct3D 8 x86 observations

Run these commands from the repository root. They read committed files from
HEAD and require neither downloaded declarations nor a Windows run.

```powershell
python -B tools/api-ledger/d3d8state_archive.py
python -B tools/api-ledger/test_d3d8state_archive.py
```

The report in `target/d3d8state-x86/` contains the revision in `commit.txt` and
the source symbols, C call sites and output lines in `d3d8-windows-evidence.csv`.
Each of the 12 set/readback lines identifies two calls with separate HRESULTs.
The 548 rows cover 536 output lines on the two devices. The 112 failing render
state queries are excluded. The release count belongs to the device, and the
inherited method retains its call-site spelling. A successful query alone
does not establish that a state is defined.

The command checks the reviewed source and output hashes and the recorded
exit code. The source symbols are independent of the WinMD and legacy
declaration catalogs. No observation floor or dashboard count changes.
