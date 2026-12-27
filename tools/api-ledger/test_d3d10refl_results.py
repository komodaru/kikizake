"""Check shader stages, interface identities and rejected x86 records."""

from pathlib import Path
import unittest

from catalog import Catalog
import d3d10refl_results as reflection
import windows


ROOT = Path(__file__).resolve().parents[2]


class ReflectionResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = windows.probe_text(ROOT, "d3d10refl")
        cls.output = windows.probe_output(ROOT, "d3d10refl", "32")
        cls.rows = windows.reviewed_x86(ROOT, "d3d10refl")

    def test_direct_answers(self):
        with (ROOT / "target/win32.tsv").open(encoding="utf8") as stream:
            catalog = Catalog(stream)
        keys = set()
        self.assertEqual(len(self.rows), 48)
        self.assertEqual({n for _, _, n, _ in self.rows},
                         set(range(1, 58)) - {18, 19, 27, 28, 46, 47, 55, 56, 57})
        for api, site, n, answer in self.rows:
            self.assertEqual(len(catalog.resolve(api)), 1, api)
            keys.update(catalog.resolve(api))
            self.assertIn(api.split("_")[-1], self.source.splitlines()[site - 1])
            self.assertEqual(self.output[n - 1], (n, answer))
        self.assertEqual(len(keys), 11)

    def test_parameter_direction(self):
        for api, prefix, count in (("GetInputParameterDesc", "input 0 ", 6),
                                   ("GetOutputParameterDesc", "output 0 ", 4),
                                   ("GetResourceBindingDesc", "resource 0 ", 4)):
            answers = [line for name, _, _, line in self.rows if name.endswith("_" + api)]
            self.assertEqual(len(answers), count)
            self.assertTrue(all(line.startswith(prefix) for line in answers))

    def test_changed_evidence(self):
        with self.assertRaises(ValueError):
            reflection.bind(self.source.replace("GetDesc", "Other"), self.output)
        for i, (n, line) in enumerate(self.output):
            for replacement in ([], [(n, line + "!")], [(n + 1, line)]):
                with self.assertRaises(ValueError):
                    reflection.bind(self.source, self.output[:i] + replacement + self.output[i + 1:])
