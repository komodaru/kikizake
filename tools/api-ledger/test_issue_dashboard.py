"""Exercise the compact Issue Artifact view without network or native Windows."""

import csv
import json
from pathlib import Path
import tempfile
import unittest

import issue_dashboard as dashboard


class Dashboard(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.path = Path(directory.name)
        self.apis = [
            ("a", "function", "Windows.Win32.Graphics.Gdi", "実機結果あり", "golden+same", "golden"),
            ("b", "function", "Windows.Win32.Graphics.Gdi", "未着手候補", "", ""),
            ("c", "method", "Windows.Win32.Graphics.Direct3D9", "実機結果あり", "same", ""),
        ]
        self.tests = [("a",), ("a",), ("b",), ("",)]
        self.summary = {
            "commit": "a" * 40, "metadata": '<test>"', "unmapped_candidates": 1,
            "behavioral_depth": {"1": 1, "5+": 1},
            "test_presence": {"resolved_api_names": 2},
            "groups": {
                "all": {"total": 3, "windows": 2, "both": 1},
                "function": {"total": 2, "windows": 1, "both": 1},
                "method": {"total": 1, "windows": 1, "both": 0},
                "family.Graphics": {"total": 3, "windows": 2, "both": 1},
                "ns.Graphics.Gdi": {"total": 2, "windows": 1, "both": 1},
                "ns.Graphics.Direct3D9": {"total": 1, "windows": 1, "both": 0},
            },
        }

    def write(self):
        (self.path / "summary.json").write_text(json.dumps(self.summary), encoding="utf8")
        for name, header, rows in (
            ("windows-api.csv", ("id", "kind", "namespace", "status", "x86", "x64"), self.apis),
            ("api-tests.csv", ("id",), self.tests),
        ):
            with (self.path / name).open("w", encoding="utf-8-sig", newline="") as stream:
                writer = csv.writer(stream)
                writer.writerow(header)
                writer.writerows(rows)

    def test_presence_deduplicates_and_does_not_imply_windows_observation(self):
        self.write()
        counts = dashboard.coverage(self.path, self.summary)
        self.assertEqual(counts["all"], 2)
        self.assertEqual(counts["ns.Graphics.Gdi"], 2)
        self.assertEqual(counts["ns.Graphics.Direct3D9"], 0)
        page = dashboard.render(self.path, "123")
        self.assertIn("https://github.com/komodaru/kikizake/actions/runs/123", page)
        self.assertIn("&lt;test&gt;&quot;", page)
        self.assertNotIn('<test>"', page)
        self.assertIn('class="observed"><strong>1 / 2</strong>', page)
        self.assertIn('class="presence"><strong>2 / 2</strong>', page)
        self.assertIn('class="presence"><strong>0 / 1</strong>', page)
        self.assertIn("Graphics.Direct3D9", page)

    def test_unknown_test_api_is_rejected(self):
        self.tests.append(("unknown",))
        self.write()
        with self.assertRaises(ValueError):
            dashboard.render(self.path)

    def test_duplicate_catalog_api_is_rejected(self):
        self.apis.append(self.apis[0])
        self.write()
        with self.assertRaises(ValueError):
            dashboard.render(self.path)

    def test_summary_mismatch_is_rejected(self):
        self.summary["groups"]["all"]["windows"] = 3
        self.write()
        with self.assertRaises(ValueError):
            dashboard.render(self.path)

    def test_both_architecture_count_must_match_records(self):
        self.summary["groups"]["all"]["both"] = 0
        self.write()
        with self.assertRaises(ValueError):
            dashboard.render(self.path)

    def test_status_must_match_architecture_records(self):
        self.apis[2] = (*self.apis[2][:4], "", "")
        self.write()
        with self.assertRaises(ValueError):
            dashboard.render(self.path)

    def test_bad_link_identity_is_rejected(self):
        self.write()
        with self.assertRaises(ValueError):
            dashboard.render(self.path, '" onclick="bad')
        self.summary["commit"] = "<bad>"
        self.write()
        with self.assertRaises(ValueError):
            dashboard.render(self.path)


if __name__ == "__main__":
    unittest.main()
