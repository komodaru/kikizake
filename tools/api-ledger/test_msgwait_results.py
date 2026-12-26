"""Offline checks against the published 32-bit msgwait transcript."""

import unittest
from pathlib import Path

import msgwait_results as probe


ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "golden/probes/msgwait-32"


class MsgWaitResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / "probes/src/msgwait.c").read_text(encoding="utf-8")
        cls.output = list(enumerate((GOLDEN / "stdout.txt").read_text(encoding="utf-8").splitlines(), 1))

    def test_published_sites(self):
        self.assertEqual((GOLDEN / "src").read_text().strip(), probe.SOURCE)
        self.assertEqual((GOLDEN / "exit").read_text().strip(), "0")
        rows = probe.bind(self.source, self.output)
        self.assertEqual(rows, probe.bind(self.source.replace("\n", "\r\n"), self.output))
        expected = {
            "MsgWaitForMultipleObjects": [(98, 4), (100, 5), (107, 9), (120, 13)],
            "MsgWaitForMultipleObjectsEx": [(101, 6)],
            "GetQueueStatus": [(102, 7)],
            "WaitForSingleObject": [(117, 12), (131, 16), (135, 17)],
            "QueueUserWorkItem": [(130, 15)],
            "DdeInitializeA": [(139, 18)],
            "DdeQueryStringA": [(145, 19), (147, 20), (149, 21), (154, 23)],
            "DdeQueryStringW": [(152, 22)],
            "DdeCmpStringHandles": [(156, 24), (157, 24)],
            "DdeFreeStringHandle": [(159, 26), (160, 26), (161, 26)],
            "DdeUninitialize": [(163, 27)],
            "CreateDialogIndirectParamA": [(187, 33)],
            "SendMessageA": [(192, 34), (214, 38)],
            "IsDialogMessageA": [(225, 40)],
            "GetWindowTextA": [(227, 41)],
        }
        actual = {}
        for name, site, number, line in rows:
            self.assertEqual(self.output[number - 1], (number, line))
            actual.setdefault(name, []).append((site, number))
        self.assertEqual(expected, actual)

    def test_unique_win32_functions(self):
        names = {row[0] for row in probe.bind(self.source, self.output)}
        found = {name: [] for name in names}
        with (ROOT / "target/win32.tsv").open(encoding="utf-8") as catalog:
            for line in catalog:
                row = line.rstrip("\r\n").split("\t")
                if row[1] == "function" and row[4] in names:
                    found[row[4]].append((row[5].lower(), row[6]))
        for name, entries in found.items():
            kernel = name in {"QueueUserWorkItem", "WaitForSingleObject"}
            self.assertEqual(entries, [("kernel32.dll" if kernel else "user32.dll", name)])

    def test_changed_execution(self):
        for old, new in (("if (d) {", "if (!d) {"),
                         ("GetWindowTextA(edit, text, sizeof text);", "int GetWindowTextA(void);"),
                         ("wait_name(r), worked", "wait_name(0), worked"),
                         ("fa, fb, fc", "fa, fa, fc")):
            with self.subTest(old=old), self.assertRaises(ValueError):
                probe.bind(self.source.replace(old, new), self.output)

    def test_full_replies_required(self):
        for index, (number, line) in enumerate(self.output):
            bad = self.output.copy()
            bad[index] = number, line + " extra"
            with self.subTest(number=number), self.assertRaises(ValueError):
                probe.bind(self.source, bad)
        for number, reply in ((15, "QueueUserWorkItem: 0"), (26, "DdeFreeStringHandle 1 0 1"),
                              (33, "dialog 0"), (17, "long work item ran: failed")):
            bad = self.output.copy()
            bad[number - 1] = number, reply
            with self.assertRaises(ValueError):
                probe.bind(self.source, bad)
        for bad in (self.output[:-1], self.output + self.output[-1:], self.output[::-1],
                    [(1, text) for _, text in self.output]):
            with self.assertRaises(ValueError):
                probe.bind(self.source, bad)


if __name__ == "__main__":
    unittest.main()
