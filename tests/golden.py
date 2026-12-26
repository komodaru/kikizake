"""Check reference provenance with a miniature runner and recording."""
import importlib.util
from pathlib import Path
import re
from tempfile import TemporaryDirectory
import unittest


class Golden(unittest.TestCase):
    def test_x86_probe_images(self):
        root = Path(__file__).resolve().parents[1]
        spec = importlib.util.spec_from_file_location("probes_golden", root / "probes/golden.py")
        probes = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probes)
        images = set()
        for log in (root / "golden/probes").glob("*-32/stdout.txt"):
            for line in log.read_text(encoding="latin-1").splitlines():
                match = re.fullmatch(r"image (\S+) (\d+) (\d+) \d+", line)
                if not match:
                    continue
                path = log.parent / (match[1] + ".png")
                images.add(path)
                with self.subTest(image=path.relative_to(root)):
                    self.assertTrue(path.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"))
                    width, height, rows = probes.png_read(path)
                    self.assertEqual((width, height), (int(match[2]), int(match[3])))
                    self.assertEqual(len(rows), height)
                    self.assertTrue(all(len(row) == 3 * width for row in rows))
        self.assertTrue(images)
        self.assertEqual(images, set((root / "golden/probes").glob("*-32/*.png")))

    def test_registration_case_file_and_measurement(self):
        spec = importlib.util.spec_from_file_location("golden", Path(__file__).resolve().parents[1] / "runner/golden.py")
        golden = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(golden)
        with TemporaryDirectory() as temp:
            root = Path(temp)
            golden.ROOT = temp
            (root / "cases").mkdir()
            cases = root / "cases/gdi.txt"
            cases.write_text("case one\nend\n")
            (root / "runner").mkdir()
            header = root / "runner/apis.h"
            header.write_text("API(gdi)\n")
            digest = golden.src_hash("gdi-32")
            directory = root / "gdi-32"
            directory.mkdir()
            (directory / "src").write_text(digest)
            (directory / "exit").write_text("0")
            self.assertIn("stdout", golden.reference_error(directory, digest))
            (directory / "stdout.txt").write_text("kikizake gdi\ncase one\ndone\n")
            self.assertIsNone(golden.reference_error(directory, digest))
            (directory / "stdout.txt").write_bytes(b"kikizake gdi\ncase one\n")
            self.assertIn("without terminal done", golden.reference_error(directory, digest))
            for bad in (b"done\n", b"kikizake \ndone\n", b"case one\ndone\n"):
                (directory / "stdout.txt").write_bytes(bad)
                self.assertIn("without suite header", golden.reference_error(directory, digest))
            for bad in (b"undone\n", b"done", b"done\ncase two\n", b"done\r"):
                (directory / "stdout.txt").write_bytes(b"kikizake gdi\n" + bad)
                self.assertIn("without terminal done", golden.reference_error(directory, digest))
            (directory / "exit").write_text("139")
            self.assertIsNone(golden.reference_error(directory, digest))
            (directory / "exit").write_text("0")
            (directory / "stdout.txt").write_bytes(b"kikizake gdi\r\ncase one\r\ndone\r\n")
            self.assertIsNone(golden.reference_error(directory, digest))
            header.write_text("API(gdi)\nAPI(d3d12)\n")
            self.assertIn("stale", golden.reference_error(directory, golden.src_hash("gdi-32")))
            header.write_text("API(gdi)\n")
            cases.write_text("case two\nend\n")
            self.assertNotEqual(golden.src_hash("gdi-32"), digest)
            (directory / "exit").write_text("125")
            self.assertIn("incomplete", golden.reference_error(directory, digest))


if __name__ == "__main__":
    unittest.main()
