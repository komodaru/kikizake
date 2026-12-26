from pathlib import Path
import unittest

from catalog import Catalog
import emptyname_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class EmptyName(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "emptyname")
        cls.output = windows.probe_output(ROOT, "emptyname", "32")
        cls.rows = windows.reviewed_x86(ROOT, "emptyname")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 26)
        self.assertEqual(len({r[0] for r in self.rows}), 14)
        self.assertEqual(len({r[2] for r in self.rows}), 26)
        self.assertEqual(len({(r[0], r[2]) for r in self.rows}), len(self.rows))
        for name, _, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))

    def test_lookup_errors(self):
        self.assertEqual(
            [(name, text.split()[-3:]) for name, _, _, text in self.rows if name.startswith("Open")],
            [(name, ["0", "err", "6"]) for name in ("OpenEventA", "OpenEventW", "OpenMutexA", "OpenFileMappingA")],
        )

    def test_independent_objects(self):
        waits = [text.split(" = ")[1].split()[0] for name, _, _, text in self.rows
                 if name == "WaitForSingleObject" and text.startswith(name)]
        self.assertEqual(waits, ["258", "0", "258", "0", "258", "0", "0", "258"])
        self.assertEqual(self.rows[24], ("MapViewOfFile", 92, 25, "second view 0"))

    def test_drift(self):
        with self.assertRaises(ValueError):
            emptyname_results.bind(self.source.replace("FALSE", "TRUE"), self.output)
        for output in (self.output[:-1], self.output[::-1], [*self.output[:-1], (26, "changed")]):
            with self.assertRaises(ValueError):
                emptyname_results.bind(self.source, output)
