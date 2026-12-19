import hashlib
from pathlib import Path
import unittest

import directwrite_archive as probe


class DirectWriteArchiveTest(unittest.TestCase):
    def test_reviewed_repository_artifacts(self):
        rows = probe.collect(Path(__file__).resolve().parents[2])
        self.assertEqual(len(rows), 20)
        for arch in ("32", "64"):
            sample = [row for row in rows if row[1] == arch]
            self.assertEqual(len({row[0] for row in sample}), 10)
            self.assertIn(
                ("IDWriteFactory2.TranslateColorGlyphRun", arch, "no_color",
                 "probes/src/dwritelayout.c#L136",
                 f"golden/probes/dwritelayout-{arch}/stdout.txt#L68",
                 "TranslateColorGlyphRun 0x8898500c enumerator 0"),
                sample,
            )

    def test_rejects_changed_and_partial_archives(self):
        root = Path(__file__).resolve().parents[2]
        stdout = (root / "golden/probes/dwritelayout-32/stdout.txt").read_bytes()
        self.assertEqual(hashlib.sha256(stdout).hexdigest(), probe.STDOUT)
        self.assertEqual(len(probe.reviewed_lines(probe.SOURCE, probe.SOURCE, "0", stdout)), 75)
        for altered in (stdout[:-2], b"skip no font\n", stdout.replace(b"0x8898500c", b"0x8898500d")):
            self.assertEqual(probe.reviewed_lines(probe.SOURCE, probe.SOURCE, "0", altered), ())
        self.assertEqual(probe.reviewed_lines("changed", probe.SOURCE, "0", stdout), ())
        self.assertEqual(probe.reviewed_lines(probe.SOURCE, "stale", "0", stdout), ())
        self.assertEqual(probe.reviewed_lines(probe.SOURCE, probe.SOURCE, "139", stdout), ())


if __name__ == "__main__":
    unittest.main()
