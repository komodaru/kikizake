"""Offline tests against the public x86 outptr recording and Win32 catalog."""

from pathlib import Path
import unittest

from outptr_results import SOURCE, bind


ROOT = Path(__file__).resolve().parents[2]
GOLDEN = ROOT / "golden/probes/outptr-32"


class OutptrResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / "probes/src/outptr.c").read_text(encoding="utf8")
        text = (GOLDEN / "stdout.txt").read_text(encoding="utf8")
        cls.output = list(enumerate(text.splitlines(), 1))

    def test_recording(self):
        self.assertEqual((GOLDEN / "src").read_text().strip(), SOURCE)
        self.assertEqual((GOLDEN / "exit").read_text().strip(), "0")
        rows = bind(self.source, self.output)
        self.assertEqual(len(rows), 35)
        self.assertEqual(len({row[0] for row in rows}), 32)
        self.assertEqual([ln for _, _, ln, _ in rows],
                         sorted(set(range(1, 43)) - {9, 18, 21, 23, 31, 34, 41}))
        for name, line, ln, reply in rows:
            self.assertIn(name + "(", self.source.splitlines()[line - 1])
            self.assertEqual(reply, self.output[ln - 1][1])
        self.assertEqual([row[:3] for row in rows if row[0] == "SysAllocString"],
                         [("SysAllocString", 127, 36)])
        self.assertEqual(bind(self.source.replace("\n", "\r\n"), self.output), rows)

    def test_unique_functions(self):
        names = {name: [] for name, *_ in bind(self.source, self.output)}
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as catalog:
            for line in catalog:
                fields = line.rstrip("\n").split("\t")
                if len(fields) >= 5 and fields[4] in names:
                    names[fields[4]].append(fields[1])
        for name, kinds in names.items():
            self.assertEqual(kinds, ["function"], name)

    def test_failures_and_corruption(self):
        for _, _, ln, text in bind(self.source, self.output):
            failed = text.replace("ret 1", "ret 0") if "ret 1" in text else text.replace("ret 0", "ret other")
            for bad in (failed, text + " extra", text[:-1], text.replace("half", "HALF")):
                with self.subTest(ln=ln, bad=bad), self.assertRaises(ValueError):
                    bind(self.source, self.output[:ln-1] + [(ln, bad)] + self.output[ln:])
        for bad in (self.output[1:], self.output + self.output[:1],
                    self.output[:12] + self.output[13:11:-1] + self.output[14:]):
            with self.assertRaises(ValueError):
                bind(self.source, bad)

    def test_unexecuted_or_changed_expression(self):
        call = 'OUT("SysAllocString", (b = SysAllocString'
        for replacement in ("// " + call, "if (0) " + call, call.replace("= SysAllocString", "= Other")):
            changed = self.source.replace(call, replacement)
            with self.assertRaises(ValueError):
                bind(changed, self.output)


if __name__ == "__main__":
    unittest.main()
