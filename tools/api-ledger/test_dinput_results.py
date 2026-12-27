from pathlib import Path
import unittest

import windows


ROOT = Path(__file__).resolve().parents[2]


class InputResults(unittest.TestCase):
    def test_distinguish_info_interfaces(self):
        rows = windows.reviewed_x86(ROOT, "dinput")
        self.assertEqual(len(rows), 44)
        self.assertEqual(len({x[0] for x in rows}), 10)
        by_line = {n: (api, site, reply) for api, site, n, reply in rows}
        self.assertEqual(by_line[3][:2], ("IDirectInputDevice8A_GetDeviceInfo", 26))
        self.assertEqual(by_line[30][:2], ("IDirectInputDevice8W_GetDeviceInfo", 25))
        self.assertEqual(by_line[45][:2], ("IDirectInputDeviceA_GetDeviceInfo", 98))
        self.assertIn("0x230: 0 dwSize", by_line[3][2])
        self.assertIn("0x230: 0x80070057", by_line[30][2])
        self.assertIn("0x438: 0 dwSize", by_line[32][2])

    def test_swapped_info(self):
        source = windows.probe_text(ROOT, "dinput")
        out = windows.probe_output(ROOT, "dinput", "32")
        out[2] = (3, out[29][1])
        with self.assertRaises(ValueError):
            windows.dinput_results.bind(source, out)
