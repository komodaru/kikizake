"""Check output bindings against reviewed x86 probes and Win32 metadata."""

from pathlib import Path
import unittest

from catalog import Catalog
import casemap_results
import collate_results
import nls_results
import windows


ROOT = Path(__file__).resolve().parents[2]
PROBES = {"nls": nls_results, "collate": collate_results, "casemap": casemap_results}


class NlsResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = {}
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            cls.catalog = Catalog(stream)
        for probe, module in PROBES.items():
            source = windows.probe_text(ROOT, probe)
            output = windows.probe_output(ROOT, probe, "32")
            cls.data[probe] = source, output, module.bind(source, output)

    def test_recorded_sites(self):
        for probe, module in PROBES.items():
            with self.subTest(probe=probe):
                self.assertEqual(windows.probe_src_hash(ROOT, probe), module.SOURCE)
                source, output, rows = self.data[probe]
                lines = source.splitlines()
                for name, site, ln, text in rows:
                    self.assertIn(name + "(", lines[site - 1])
                    self.assertEqual((ln, text), output[ln - 1])
                for name in {row[0] for row in rows}:
                    self.assertEqual(len(self.catalog.resolve(name)), 1, name)

    def test_nls_conditional_expressions(self):
        rows = self.data["nls"][2]
        self.assertEqual(len(rows), 237)
        self.assertEqual(len({row[0] for row in rows}), 19)
        self.assertEqual([ln for name, _, ln, _ in rows if name == "GetLastError"],
                         [10, 12, 14, 25, 27, 29, 31, 33, 62])
        self.assertEqual([line for _, line, ln, _ in rows if ln == 65], [73, 74, 75, 76, 76])
        self.assertEqual([line for _, line, ln, _ in rows if ln == 87], [82, 83])
        self.assertEqual({ln for _, _, ln, _ in rows}, set(range(1, 105)) - {102})

    def test_collation_tables(self):
        rows = self.data["collate"][2]
        self.assertEqual([ln for _, _, ln, _ in rows], [*range(39, 77), *range(221, 365)])
        self.assertEqual({(name, site) for name, site, _, _ in rows}, {("CompareStringW", 25)})

    def test_case_rows(self):
        rows = self.data["casemap"][2]
        self.assertEqual(len(rows), 1946 * 4)
        self.assertEqual([row[1] for row in rows[:4]], [11, 12, 14, 15])
        self.assertEqual(rows[-1][2], 1946)

    def test_reject_partial_or_reordered(self):
        for probe, module in PROBES.items():
            source, output, _ = self.data[probe]
            with self.subTest(probe=probe):
                with self.assertRaises(ValueError):
                    module.bind(source.replace("int main(void)", "int other(void)"), output)
                for altered in (output[:-1], output[::-1], output + output[:1]):
                    with self.assertRaises(ValueError):
                        module.bind(source, altered)
                swapped = output.copy()
                swapped[0], swapped[1] = (1, output[1][1]), (2, output[0][1])
                with self.assertRaises(ValueError):
                    module.bind(source, swapped)

    def test_reject_wrong_expression_or_format(self):
        for probe, ln, old, new in (
            ("nls", 10, "need 0", "need 1"),
            ("nls", 87, "width 2", "width 3"),
            ("collate", 39, "11111111", "1111111"),
            ("collate", 364, "22222222", "33333333"),
            ("casemap", 1, "lcmap up 0041", "lcmap up 0000"),
            ("casemap", 1947, "1946", "1945"),
        ):
            with self.subTest(probe=probe, line=ln):
                source, output, _ = self.data[probe]
                altered = output.copy()
                changed = output[ln - 1][1].replace(old, new, 1)
                self.assertNotEqual(changed, output[ln - 1][1])
                altered[ln - 1] = ln, changed
                with self.assertRaises(ValueError):
                    PROBES[probe].bind(source, altered)


if __name__ == "__main__":
    unittest.main()
