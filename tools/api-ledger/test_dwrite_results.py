"""Check the x86 call sites against both DirectWrite recordings."""

from pathlib import Path
import unittest

from catalog import Catalog
import directwrite_archive
import windows


ROOT = Path(__file__).resolve().parents[2]


class DirectWriteResults(unittest.TestCase):
    def test_identities(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        identities = set()
        for probe in ("dwfont", "dwritelayout"):
            calls = windows.probe_calls(ROOT, probe)
            output = dict(windows.probe_output(ROOT, probe, "32"))
            for api, site, n, text in windows.reviewed_x86(ROOT, probe):
                self.assertIn(site, calls[api])
                self.assertEqual(output[n], text)
                key = ("Windows.Win32.Graphics.DirectWrite", *api.split("_"))
                self.assertEqual(catalog.resolve(api), {key})
                self.assertNotIn(key, identities)
                identities.add(key)
        self.assertEqual(len(identities), 12)

    def test_font_fields(self):
        rows = windows.reviewed_x86(ROOT, "dwfont")
        by_site = {site: (n, text) for _, site, n, text in rows}
        self.assertEqual(set(by_site), {180, 187, 57, 67, 69, 75, 101, 116, 153})
        self.assertEqual(by_site[187], (1, "factory 00000000 collection 00000000"))
        self.assertTrue(by_site[75][1].endswith("1f600:0"))
        self.assertNotIn(":7", by_site[75][1])
        self.assertIn("path 00000000", by_site[101][1])
        self.assertTrue(by_site[101][1].endswith("short 8007007a"))

    def test_layout_archive(self):
        archive = directwrite_archive.collect(ROOT)
        rows = windows.reviewed_x86(ROOT, "dwritelayout")
        self.assertEqual([n for _, _, n, _ in rows], [12, 64, 72])
        for api, site, n, text in rows:
            self.assertIn((api.replace("_", "."), "32", "success",
                           f"probes/src/dwritelayout.c#L{site}",
                           f"golden/probes/dwritelayout-32/stdout.txt#L{n}", text), archive)

    def test_changed_recordings(self):
        for probe in ("dwfont", "dwritelayout"):
            source = windows.probe_text(ROOT, probe)
            output = windows.probe_output(ROOT, probe, "32")
            _, bind = windows.X86_PROBES[probe]
            with self.assertRaises(ValueError):
                bind(source.replace("IDWrite", "Other"), output)
            for i, (n, text) in enumerate(output):
                for replacement in ([], [(n, text + "!")], [(n + 1, text)]):
                    with self.assertRaises(ValueError):
                        bind(source, output[:i] + replacement + output[i + 1:])
