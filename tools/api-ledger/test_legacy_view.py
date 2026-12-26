"""Offline checks for the optional legacy x86 viewer."""

import csv
import json
from pathlib import Path
import tempfile
import unittest

import legacy
import legacy_view as view


class LegacyView(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.directory = Path(tmp.name)
        (self.directory / "commit.txt").write_text("a" * 40 + "\n", encoding="ascii")
        self.inputs = [["suite", "arch", "status", "source_sha256_or_reason"],
                       ["ddraw", "32", "unverified", "private diagnostic"],
                       ["opengl", "32", "same source", "c" * 64],
                       ["d3d7", "32", "same source", "b" * 64]]
        self.inventory = ["id scope interface name status sample_case case_source observed_x86 source_sha256".split()]
        for scope in ("directdraw", "direct3d-1-7", "desktop-gl-1.1", "wgl-core"):
            pin = legacy.GROUPS[scope]
            self.inventory.append([scope + ":Example", scope, "", "Example", "no mapped declaration",
                                   "", "", "", legacy.PINS[pin][1]])
        self.inventory[3][4:8] = ["declared", "input", "cases/opengl.txt#L3", "yes"]
        self.inventory[4][4:7] = ["declared", "only", "cases/opengl.txt#L4"]
        self.evidence = ["id arch case golden result".split(),
                         ["desktop-gl-1.1:Example", "32", "observed", "golden/opengl-32/stdout.txt#L7", "glerr 500"]]

    def generate(self):
        for name, rows in [("test-presence", self.inventory), ("windows-inputs", self.inputs),
                           ("windows-evidence", self.evidence)]:
            with (self.directory / f"legacy-{name}.csv").open("w", encoding="utf-8-sig", newline="") as f:
                csv.writer(f).writerows(rows)
        view.generate(self.directory)

    def test_independent_samples_and_unverified_archive(self):
        self.generate()
        page = (self.directory / "legacy.html").read_text(encoding="utf8")
        data = json.loads(page.split('type="application/json">')[1].split("</script>")[0])
        self.assertEqual(data["sha"], "a" * 40)
        self.assertFalse(data["verified"]["directdraw"])
        self.assertNotIn("private diagnostic", page)
        self.assertNotIn(str(self.directory), page)
        self.assertEqual(data["groups"]["desktop-gl-1.1"][0][1:], [
            "input", "cases/opengl.txt#L3", ["observed", "golden/opengl-32/stdout.txt#L7", "glerr 500"]])
        self.assertEqual(data["groups"]["wgl-core"][0][1:], ["only", "cases/opengl.txt#L4", None])
        self.assertFalse((self.directory / "index.html").exists())

    def test_reject_duplicate_or_missing_rows(self):
        for table in [self.evidence, self.inventory, self.inputs]:
            table.append(table[1])
            with self.assertRaises(ValueError):
                self.generate()
            table.pop()
            first = table.pop(1)
            with self.assertRaises(ValueError):
                self.generate()
            table.insert(1, first)

    def test_reject_mismatched_or_unsafe_data(self):
        for row, column, value in [
            (self.evidence[1], 0, "desktop-gl-1.1:Other"), (self.evidence[1], 1, "64"),
            (self.evidence[1], 2, "</script>"), (self.evidence[1], 3, "golden/ddraw-32/stdout.txt#L7"),
            (self.evidence[1], 4, "private diagnostic"), (self.inventory[3], 6, "file:///local"),
            (self.inventory[3], 7, ""), (self.inventory[3], 8, "0" * 64),
            (self.inputs[2], 2, "unverified"), (self.inputs[2], 3, "bad"),
        ]:
            old, row[column] = row[column], value
            with self.subTest(column=column, value=value), self.assertRaises(ValueError):
                self.generate()
            row[column] = old

    def test_reject_unpinned_links(self):
        (self.directory / "commit.txt").write_text("main", encoding="ascii")
        with self.assertRaises(ValueError):
            self.generate()


if __name__ == "__main__":
    unittest.main()
