"""Offline checks for the committed x86 DirectShow capture."""

from collections import defaultdict
from pathlib import Path
import unittest

import dshow_results as dshow


ROOT = Path(__file__).resolve().parents[2]


class DirectShowResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / "probes/src/dshow.c").read_text(encoding="utf8")
        capture = ROOT / "golden/probes/dshow-32"
        cls.stamp = (capture / "src").read_text(encoding="ascii").strip()
        cls.status = (capture / "exit").read_text(encoding="ascii").strip()
        text = (capture / "stdout.txt").read_text(encoding="utf8")
        cls.output = list(enumerate(text.splitlines(), 1))
        cls.rows = dshow.bind(cls.source, cls.output)

    def test_reviewed_capture(self):
        self.assertEqual(self.stamp, dshow.SOURCE)
        self.assertEqual(self.status, "0")
        self.assertEqual(len(self.rows), 87)
        self.assertEqual(len({row[0] for row in self.rows}), 58)
        self.assertEqual(len(set(self.rows)), len(self.rows))
        for api, site, ln, result in self.rows:
            self.assertEqual(self.output[ln - 1], (ln, result))
            method = api.partition("_")[2] or api
            self.assertIn(method + "(", self.source.splitlines()[site - 1])
        self.assertEqual(dshow.bind(self.source.replace("\n", "\r\n"), self.output), self.rows)

    def test_distinct_sites_and_declaring_interfaces(self):
        sites = {(ln, api, site) for api, site, ln, _ in self.rows}
        for row in (
            (8, "IMediaSeeking_GetTimeFormat", 306),
            (8, "IMediaSeeking_IsFormatSupported", 307),
            (24, "IMediaControl_Pause", 352),
            (32, "IMediaControl_Run", 371),
            (45, "IMediaControl_Run", 398),
            (59, "CoCreateInstance", 153),
            (60, "IFilterGraph_AddFilter", 156),
            (62, "IUnknown_QueryInterface", 162),
            (63, "IVMRFilterConfig_GetRenderingMode", 166),
            (70, "IEnumFilters_Next", 186),
            (71, "IVMRWindowlessControl_GetNativeVideoSize", 189),
            (97, "IVMRFilterConfig9_GetRenderingMode", 166),
            (105, "IVMRWindowlessControl9_GetNativeVideoSize", 189),
        ):
            self.assertIn(row, sites)
        self.assertFalse(any(site in (152, 185, 261, 275, 410) for _, _, site in sites))
        self.assertNotIn("IVMRWindowlessControl9_RepaintVideo", {row[0] for row in self.rows})

    def test_exclude_failures_and_environment_specific_lines(self):
        excluded = {2, 13, 22, 27, 30, 31, 34, 35, 36, 37, 40, 41, 44, 46, 51, 54,
                    61, 72, 73, 78, 79, 83, 84, 85, 91, 95, 106, 107, 111, 112,
                    113, 119, 120, 125}
        self.assertFalse(excluded & {row[2] for row in self.rows})

    def test_reject_changed_receiver_iid_or_call(self):
        for old, new in (("GetDuration(ms,", "GetDuration(mp,"),
                         ("&IID_IVMRFilterConfig,", "&IID_IVMRFilterConfig9,"),
                         ("hr = fc->lpVtbl->GetRenderingMode", "// hr = fc->lpVtbl->GetRenderingMode")):
            with self.subTest(old=old), self.assertRaises(ValueError):
                dshow.bind(self.source.replace(old, new), self.output)

    def test_full_lines_and_capture_order(self):
        for ln in {row[2] for row in self.rows} | {58, 92, 126}:
            changed = self.output.copy()
            changed[ln - 1] = (ln, changed[ln - 1][1] + " extra")
            with self.subTest(ln=ln), self.assertRaises(ValueError):
                dshow.bind(self.source, changed)
        for bad in (self.output[:-1], self.output + self.output[-1:],
                    self.output[:2][::-1] + self.output[2:],
                    [(1, "create 80004005")] + self.output[1:],
                    self.output[:31] + [(32, "Run 00000001")] + self.output[32:]):
            with self.assertRaises(ValueError):
                dshow.bind(self.source, bad)

    def test_unique_winmd_names(self):
        catalog = defaultdict(set)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            for line in stream:
                _, kind, namespace, owner, name, _, entry = line.rstrip("\r\n").split("\t")
                if kind == "method":
                    catalog[owner + "_" + name].add((namespace, owner, name))
                elif kind == "function":
                    for spelling in (name, entry):
                        catalog[spelling].add((namespace, owner, name))
        identities = set()
        for api in {row[0] for row in self.rows}:
            self.assertEqual(len(catalog[api]), 1, api)
            identity = next(iter(catalog[api]))
            namespace = "System.Com" if api in ("CoCreateInstance", "IUnknown_QueryInterface") else "Media.DirectShow"
            self.assertEqual(identity[0], "Windows.Win32." + namespace)
            identities.add(identity)
        self.assertEqual(len(identities), 58)


if __name__ == "__main__":
    unittest.main()
