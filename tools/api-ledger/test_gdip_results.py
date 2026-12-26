from pathlib import Path
import unittest

import windows


ROOT = Path(__file__).resolve().parents[2]


class BitmapResults(unittest.TestCase):
    def test_double_lock_and_invalid_stream(self):
        rows = windows.reviewed_x86(ROOT, "gdip")
        self.assertEqual(len(rows), 217)
        self.assertEqual(len({r[0] for r in rows}), 18)
        self.assertEqual(len({r[2] for r in rows}), 84)
        self.assertEqual([line for _, line, n, _ in rows if n == 60], [220, 221, 222, 223])
        self.assertEqual({s for _, _, n, s in rows if n == 60}, {"  double lock 0 8 unlock 0 7"})
        self.assertIn(("GdipCreateBitmapFromStream", 103, 79, "  load 2"), rows)

    def test_call_and_transcript(self):
        source = windows.probe_text(ROOT, "gdip")
        output = windows.probe_output(ROOT, "gdip", "32")
        with self.assertRaises(ValueError):
            windows.gdip_results.bind(source.replace("GdipGetImagePalette(b,", "other(b,"), output)
        for bad in (output[:-1], output[:59] + [(60, "  double lock 0 8 unlock 7 0")] + output[60:]):
            with self.assertRaises(ValueError):
                windows.gdip_results.bind(source, bad)
