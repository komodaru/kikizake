import unittest
from pathlib import Path

import catalog
import gdipfont_results as subject
import windows

ROOT = Path(__file__).resolve().parents[2]


class GdipFont(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "gdipfont")
        cls.out = windows.probe_output(ROOT, "gdipfont", "32")
        cls.rows = subject.bind(cls.source, cls.out)

    def test_integration(self):
        self.assertEqual(windows.reviewed_x86(ROOT, "gdipfont"), self.rows)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            cat = catalog.Catalog(stream)
        self.assertEqual(len(self.rows), 15)
        self.assertEqual(len({name for name, *_ in self.rows}), 15)
        for name, site, n, result in self.rows:
            (key,) = cat.resolve(name)
            self.assertEqual(key[1:], ("Apis", name))
            self.assertEqual(cat.entries[key][2], name)
            self.assertEqual(self.out[n - 1], (n, result))

    def test_success_fields(self):
        expected = {
            "GdipNewPrivateFontCollection": (180, 5, "private collection 0"),
            "GdipPrivateAddMemoryFont": (183, 6, "private add memory 0"),
            "GdipCreateFontFamilyFromName": (116, 7, "] 0 name ["),
            "GdipGetFamilyName": (192, 10, "generic 0: 0 name 0 nonempty 1"),
            "GdipGetFontCollectionFamilyList": (203, 14, "0 sought 0 NULL list 2"),
            "GdipCreateFont": (226, 21, "font unit 3: 0 size 24.0 unit 3"),
            "AddFontResourceExW": (278, 32, "GDI private font 1"),
            "GdipCreateFontFromLogfontW": (301, 33, "logfont 0: 0 unit 0 size valid 1"),
            "EnumFontFamiliesExW": (327, 37, "0 calls 1 truetype 1 em>0 1"),
            "GetOutlineTextMetricsW": (334, 38, "need>=sizeof 1 got==need 1 otmSize==need 1"),
            "GetOutlineTextMetricsA": (152, 49, "A limit 3 result valid 1 writes 1 beyond unchanged 1 names zero 1"),
            "GdipDeletePrivateFontCollection": (351, 52, "private delete 0"),
        }
        for i, suffix in enumerate(("SansSerif", "Serif", "Monospace")):
            expected["GdipGetGenericFontFamily" + suffix] = (191, 10+i, f"generic {i}: 0 name 0 nonempty 1")
        for name, line, n, text in self.rows:
            call, row, field = expected.pop(name)
            self.assertEqual((line, n), (call, row))
            self.assertIn(field, text)
        self.assertFalse(expected)

    def reject(self, source, output):
        with self.assertRaises(ValueError):
            subject.bind(source, output)

    def test_source_changes(self):
        for old, new in (
            ("typedef int GpStatus;", "typedef unsigned short GpStatus;"),
            ("#include", "#define GdipCreateFont other\n#include"),
            ("gen[i](&f)", "gen[0](&f)"),
            ("SansSerif, GdipGetGenericFontFamilySerif", "Serif, GdipGetGenericFontFamilySansSerif"),
            ("s ? s :", "s ? 0 :"),
            ("int u = -1", "int u = 3"),
            ("0xcc, need + 1", "0, need + 1"),
            ("outline_limits(dc, 0)", "outline_limits(dc, 1)"),
            ("return 0;", "return 1;"),
            ("!lstrcmpW", "lstrcmpW"),
            ("if (!s)", "if (s)"),
            ("&h2);", "&h);"),
        ):
            changed = self.source.replace(old, new, 1)
            self.assertNotEqual(changed, self.source)
            self.reject(changed, self.out)
        for line in {r[1] for r in self.rows}:
            lines = self.source.splitlines(True)
            lines[line-1] = "// " + lines[line-1]
            self.reject("".join(lines), self.out)

    def test_output_changes(self):
        def reject(texts):
            self.reject(self.source, list(enumerate(texts, 1)))
        raw = [text for _, text in self.out]
        for i in range(len(raw)):
            reject(raw[:i] + raw[i+1:])
            reject(raw[:i] + raw[i:i+1] + raw[i:])
            reject(raw[:i] + [raw[i] + " "] + raw[i+1:])
            if i:
                reject(raw[:i-1] + [raw[i], raw[i-1]] + raw[i+1:])
        self.reject(self.source, list(enumerate(raw)))
        for n, old, new in (
            (7, "] 0 name", "] 14 name"), (10, "0: 0 name 0", "0: 2 name 2"),
            (14, "sought 0 NULL list 2", "sought 2 NULL list 0"),
            (21, "unit 3: 0", "unit 3: 2"), (21, "64.000", "0.000"),
            (28, "got 5", "got -1"), (32, "font 1", "font 0"),
            (33, "name 1", "name 0"), (37, "calls 1", "calls 0"),
            (38, "got==need 1", "got==need 0"), (49, "writes 1", "writes 0"),
            (49, "unchanged 1", "unchanged 0"), (52, "delete 0", "delete 2"),
        ):
            bad = raw.copy()
            bad[n-1] = bad[n-1].replace(old, new)
            self.assertNotEqual(raw, bad)
            reject(bad)


if __name__ == "__main__":
    unittest.main()
