"""Check the x86 d3d7state bindings against the recorded probe and Win32 catalog."""

from pathlib import Path
import unittest

from catalog import Catalog
import d3d7state_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class D3d7StateResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "d3d7state")
        cls.output = windows.probe_output(ROOT, "d3d7state", "32")
        cls.rows = d3d7state_results.bind(cls.source, cls.output)

    def test_record_and_catalog(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "d3d7state"), d3d7state_results.SOURCE)
        self.assertEqual([(api, site, ln) for api, site, ln, _ in self.rows], [
            ("IDirectDraw7_EnumSurfaces", 75, 5),
            ("IDirectDraw7_CreateSurface", 46, 27),
            ("IDirectDrawSurface7_Blt", 182, 28),
            ("IDirectDrawSurface7_Lock", 184, 29),
            ("IDirectDraw7_CreateSurface", 46, 37),
        ])
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        for api, site, ln, reply in self.rows:
            matches = catalog.resolve(api)
            self.assertEqual(len(matches), 1, api)
            keys.update(matches)
            self.assertIn(api + "(", self.source.splitlines()[site - 1])
            self.assertEqual(self.output[ln - 1], (ln, reply))
        self.assertEqual(len(keys), 4)

    def test_success_conditions(self):
        lines = self.source.splitlines()
        self.assertIn("(*(int *)ctx)++", lines[67])
        self.assertIn("int n = 0;", lines[73])
        self.assertIn('if (FAILED(hr)) printf("EnumSurfaces', lines[75])
        self.assertIn("surfaces(dd)", lines[227])
        self.assertIn("zbuffer(dd, mem, 16", lines[176])
        self.assertIn("zbuffer(dd, mem | DDSCAPS_3DDEVICE, 16", lines[257])
        self.assertIn("SUCCEEDED(IDirectDrawSurface7_Lock", lines[183])
        self.assertIn("row[1], row[2], row[5], row[6]", lines[185])
        self.assertTrue({3, 26, 30, 35, 36, 38, 40, 44, 45}.isdisjoint(r[2] for r in self.rows))

    def test_reject_changed_calls_and_guards(self):
        for old, new in [("int n = 0;", "int n = 1;"),
                         ("SUCCEEDED(IDirectDrawSurface7_Lock", "FAILED(IDirectDrawSurface7_Lock"),
                         ("IDirectDraw7_CreateSurface", "IDirectDraw4_CreateSurface"),
                         ("row[5]", "row[4]")]:
            with self.subTest(old=old), self.assertRaises(ValueError):
                d3d7state_results.bind(self.source.replace(old, new), self.output)

    def test_reject_missing_reordered_or_edited_replies(self):
        for output in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                d3d7state_results.bind(self.source, output)
        for ln, reply in [(4, "EnumSurfaces 0x80070057"), (5, "surfaces with a render target 0"),
                          (27, "CreateSurface z16 0x88760091"), (28, "DEPTHFILL 0x80070057"),
                          (29, "depth row 3: 0000 0000 0000 0000"), (37, "CreateSurface z24 0")]:
            edited = self.output.copy()
            edited[ln - 1] = ln, reply
            with self.subTest(line=ln), self.assertRaises(ValueError):
                d3d7state_results.bind(self.source, edited)


if __name__ == "__main__":
    unittest.main()
