"""Protect the distinction between method replies and queued event status."""

from pathlib import Path
import unittest

from catalog import Catalog
import mfsession_results
import windows


ROOT = Path(__file__).resolve().parents[2]


class MfsessionResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "mfsession")
        cls.output = windows.probe_output(ROOT, "mfsession", "32")
        cls.rows = mfsession_results.bind(cls.source, cls.output)
        cls.by_output = {}
        for api, site, ln, _ in cls.rows:
            cls.by_output.setdefault(ln, set()).add((api, site))

    def test_catalog_and_record(self):
        self.assertEqual(windows.probe_src_hash(ROOT, "mfsession"), mfsession_results.SOURCE)
        self.assertEqual(len(self.rows), 148)
        self.assertEqual(len(self.by_output), 77)
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        resolved = set()
        lines = self.source.splitlines()
        for name, site, ln, text in self.rows:
            keys = catalog.resolve(name)
            self.assertEqual(len(keys), 1, name)
            resolved.update(keys)
            if name == "MFCreateCollection":
                self.assertIn('"MFCreateCollection"', lines[199])
                self.assertIn("create_collection(&col)", lines[site - 1])
            else:
                self.assertIn(name + "(", lines[site - 1])
            self.assertEqual(self.output[ln - 1], (ln, text))
        self.assertEqual(len(resolved), 46)

    def test_topology_and_clone(self):
        for ln in range(3, 7):
            self.assertEqual({site for _, site in self.by_output[ln]}, {89, 91, 93, 94, 96})
        self.assertEqual(self.by_output[17], {("IMFTopologyNode_GetOutput", 122)})
        self.assertEqual(self.by_output[18], {("IMFTopologyNode_GetInput", 126)})
        self.assertEqual(self.by_output[31], {("IMFTopology_CloneFrom", 161),
                                             ("IMFTopology_GetNodeCount", 163),
                                             ("IMFTopology_GetNodeByID", 165)})
        self.assertEqual(self.by_output[34], {("IMFTopologyNode_DisconnectOutput", 187)})
        self.assertEqual(self.by_output[35], {("IMFTopology_RemoveNode", 190)})
        self.assertEqual(self.by_output[38], {("MFCreateCollection", 202)})

    def test_event_status_is_separate(self):
        for call, event in ((45, 46), (80, 81), (88, 89)):
            self.assertTrue(all(api.startswith("IMFMediaSession_") for api, _ in self.by_output[call]))
            self.assertEqual(self.by_output[event], {("IMFMediaEvent_GetType", 39),
                                                    ("IMFMediaEvent_GetValue", 50),
                                                    ("IMFMediaEvent_GetStatus", 40)})
        self.assertNotIn(("IMFMediaEvent_GetStatus", 40), self.by_output[78])
        self.assertEqual({site for _, site in self.by_output[52]}, {39, 46, 47, 50})
        self.assertEqual({site for _, site in self.by_output[53]}, {39, 45, 50, 53})
        self.assertTrue({7, 13, 24, 39, 43, 44, 58, 59, 71, 72, 79, 91, 94, 97, 98}.isdisjoint(self.by_output))

    def test_reject_changed_control_flow(self):
        with self.assertRaises(ValueError):
            mfsession_results.bind(self.source.replace("create_collection(&col)", "E_NOTIMPL"), self.output)
        for changed in (self.output[:-1], self.output[::-1], self.output + self.output[:1]):
            with self.assertRaises(ValueError):
                mfsession_results.bind(self.source, changed)

    def test_exact_replies(self):
        for ln in self.by_output:
            changed = self.output.copy()
            changed[ln - 1] = ln, self.output[ln - 1][1] + " extra"
            with self.subTest(line=ln), self.assertRaises(ValueError):
                mfsession_results.bind(self.source, changed)
        for a, b in ((3, 4), (20, 21), (25, 37), (46, 78), (53, 63), (65, 89)):
            changed = self.output.copy()
            changed[a - 1] = a, self.output[b - 1][1]
            with self.subTest(line=a), self.assertRaises(ValueError):
                mfsession_results.bind(self.source, changed)


if __name__ == "__main__":
    unittest.main()
