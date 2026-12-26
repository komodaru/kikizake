from pathlib import Path
import unittest

from catalog import Catalog
import msgwidth_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MessageWidth(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "msgwidth")
        cls.output = windows.probe_output(ROOT, "msgwidth", "32")
        cls.rows = windows.reviewed_x86(ROOT, "msgwidth")

    def test_sites(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        self.assertEqual(len(self.rows), 18)
        self.assertEqual(len({r[0] for r in self.rows}), 13)
        self.assertEqual(len({r[2] for r in self.rows}), 18)
        self.assertEqual(len({(r[0], r[2]) for r in self.rows}), len(self.rows))
        for name, _, ln, text in self.rows:
            self.assertEqual(len(catalog.resolve(name)), 1)
            self.assertEqual(self.output[ln - 1], (ln, text))

    def test_message_result(self):
        sends = [(site, ln, text.split()[-1]) for name, site, ln, text in self.rows if name == "SendMessageA"]
        self.assertEqual(sends, [(98, 13, "ffffffff89abcdef"), (56, 26, "ffffffff89abcdef")])
        self.assertEqual(self.rows[-1][-1], "DialogBoxIndirectParam 0000000076543210")

    def test_exclusions(self):
        self.assertFalse(any("Ptr" in name for name, *_ in self.rows))
        self.assertTrue({18, 31, 49}.isdisjoint(ln for _, _, ln, _ in self.rows))

    def test_drift(self):
        with self.assertRaises(ValueError):
            msgwidth_results.bind(self.source.replace("SendMessageA", "SendMessageW"), self.output)
        for output in (self.output[:-1], self.output[::-1], [*self.output[:-1], (50, "changed")]):
            with self.assertRaises(ValueError):
                msgwidth_results.bind(self.source, output)
