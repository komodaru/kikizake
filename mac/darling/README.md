# The Darling project's test suite on a real Mac

`.github/workflows/darling.yml` builds [darling-testsuite](https://github.com/darlinghq/darling-testsuite)
(tests MIT-0, helpers MPL-2.0) at a fixed revision on a macOS 26 Intel machine, runs its 95 tests
and compares which of them macOS passes with [results.txt](results.txt), one line per test: `run`
(passed), `fail` or `notrun`. Nothing of the suite is kept in this repository.

A test that macOS passes is one that an implementation of macOS has to pass. macOS passes 90. The
five others say nothing about macOS:

| test | why macOS does not pass it |
|---|---|
| `libxpc.dylib/test_basic_*_mach` (4) | their server is a service of launchd, which the suite's own installer registers and this workflow does not |
| `AppKit.framework/test_NSColor_colorUsingColorSpaceNamedevice` | the test ends with `exit(1)` whatever it finds |

The tests that read files take them from the installed `resource` directory
(`DARLING_TESTSUITE_RESOURCE_PATH`).

The workflow is started by hand: Macs are few and their queue is long.
