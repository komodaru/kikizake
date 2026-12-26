from pathlib import Path
import unittest

import windows


class BrushResults(unittest.TestCase):
    def test_path_gradient_outputs(self):
        rows = windows.reviewed_x86(Path(__file__).resolve().parents[2], "gdipbrush")
        self.assertEqual(len(rows), 43)
        self.assertEqual(len({x[0] for x in rows}), 25)
        self.assertEqual([sum(n == line for _, _, n, _ in rows) for line in range(377, 381)], [1, 1, 8, 8])
        self.assertEqual([s for name, s, *_ in rows if name == "GdipCreateHatchBrush"], [126, 126])

    def test_wrong_field_or_call(self):
        root = Path(__file__).resolve().parents[2]
        source = windows.probe_text(root, "gdipbrush")
        out = windows.probe_output(root, "gdipbrush", "32")
        for invalid in (out[:-1], out + out[-1:], out[:378] + [(379, out[379][1])] + out[379:]):
            with self.assertRaises(ValueError):
                windows.gdipbrush_results.bind(source, invalid)
        with self.assertRaises(ValueError):
            windows.gdipbrush_results.bind(source.replace("GdipGetPathGradientRect(b,", "other(b,"), out)
