# Windows API ledger

The [test workflow](../../.github/workflows/test.yml) publishes the `windows-api-ledger`
artifact for each tested revision. Extract it and open `index.html` in a browser.
Search by API, DLL or interface. Click a name for links to the exact revision's case,
Windows output and runner code. The index works offline. Evidence links open GitHub.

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

## Declared test presence

The job summary and `summary.md` also report test presence separately from
Windows observations. A test is present for an API name when a committed case
contains an instruction with a reviewed API binding in `windows.py`, or when an
instruction in a [recorded suite](../../spec/calls-suites.txt) has an explicit
API expectation in [calls.txt](../../spec/calls.txt). Windows output, test
success, runner source references, implicit setup calls and comments do not
establish presence. The existing Windows observation floor is unchanged.

`test-presence.csv` lists each name in the pinned SDK inventory with its
status and one example case location. This is a lower bound: **no mapped
declaration** is unknown, not proof no test exists. Extend the reviewed mappings
to make additional cases visible. Ambiguous symbols and APIs outside the SDK
inventory are listed separately in `unmapped-test-declarations.csv` and do not
count toward the percentage.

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
  `windows-inputs.csv` identifies the inputs by hash.
* Extend the [recorded suites](../../spec/calls-suites.txt) or add a binding in
  `windows.py` backed by a Windows case. Confirm the result and review the diff
  between `target/api-ledger/observed.txt` and [observed.txt](observed.txt).
  Commit newly confirmed API and architecture pairs to protect them. Losing a
  protected pair fails the job even if the overall count grows. Investigate missing
  observations before changing the baseline. Review denominator changes separately
  when updating the metadata pin.
