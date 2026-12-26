"""Verify vtable calls in the recorded x86 Media Engine probe."""

from pathlib import Path
import re
import unittest

from catalog import Catalog
import mfengine_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MfengineResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "mfengine")
        cls.output = windows.probe_output(ROOT, "mfengine", "32")
        cls.rows = mfengine_results.bind(cls.source, cls.output)

    def test_record_and_catalog(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "mfengine"), mfengine_results.SOURCE)
        self.assertEqual(len(self.rows), 52)
        self.assertEqual(len({ln for _, _, ln, _ in self.rows}), 25)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for api, site, ln, text in self.rows:
            matches = catalog.resolve(api)
            self.assertEqual(len(matches), 1, api)
            keys.update(matches)
            self.assertEqual((ln, text), self.output[ln - 1])
        self.assertEqual(len(keys), 31)

    def test_method_slots(self):
        # The probe explicitly numbers COM slots. Check the enum against
        # declaration order after IUnknown's three slots, including the
        # numeric calls on the class factory and error interface.
        methods = {name: [] for name in ("IMFMediaEngine", "IMFMediaEngineClassFactory", "IMFMediaError")}
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            for line in stream:
                _, kind, ns, typ, name, *_ = line.split("\t")
                if ns != "Windows.Win32.Media.MediaFoundation" or typ not in methods:
                    continue
                if kind == "base":
                    self.assertEqual(name, "IUnknown")
                if kind == "method":
                    methods[typ].append(name)
        self.assertEqual(methods["IMFMediaEngineClassFactory"][0], "CreateInstance")
        self.assertEqual(methods["IMFMediaError"][0], "GetErrorCode")
        enum = "\n".join(self.source.splitlines()[101:105])
        slots = {token.rstrip("_"): int(index) for token, index in re.findall(r"(\w+) = (\d+)", enum)}
        for method, slot in slots.items():
            self.assertEqual(methods["IMFMediaEngine"][slot - 3], method)
        for api, *_ in self.rows:
            if api.startswith("IMFMediaEngine_"):
                self.assertIn(api.split("_", 1)[1], slots)

    def test_distinct_phases(self):
        def sites(ln):
            return {site for _, site, n, _ in self.rows if n == ln}

        self.assertEqual(sites(12), {233})
        self.assertEqual(sites(21), {261, 265})
        self.assertEqual(sites(34), {287, 288, 289, 290})
        self.assertEqual(sites(58), {333, 334})
        self.assertEqual(sites(59), {335, 336})
        self.assertFalse(sites(11))
        self.assertFalse(sites(64))

    def test_reject_edited_slot_or_answer(self):
        with self.assertRaises(ValueError):
            mfengine_results.bind(self.source.replace("Play = 32", "Play = 33"), self.output)
        for altered in (self.output[::-1], self.output[:-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                mfengine_results.bind(self.source, altered)
        for ln in {row[2] for row in self.rows}:
            changed = self.output.copy()
            changed[ln - 1] = ln, self.output[ln - 1][1] + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                mfengine_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
