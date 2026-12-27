"""Check reference provenance with a miniature runner and recording."""
import importlib.util
from pathlib import Path
import re
import struct
import zlib
from tempfile import TemporaryDirectory
import unittest


class Golden(unittest.TestCase):
    def test_deviceless_answer_never_replaces_audio_evidence(self):
        root = Path(__file__).resolve().parents[1]
        spec = importlib.util.spec_from_file_location("runner_golden", root / "runner/golden.py")
        golden = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(golden)
        with TemporaryDirectory() as directory:
            heard, silent = Path(directory) / "heard", Path(directory) / "silent"
            for suite, line in golden.NO_ENDPOINT.items():
                heard.write_text("case a\nok\n")
                silent.write_text(f"case a\n{line}\n")
                for bits in (32, 64):
                    name = f"{suite}-{bits}"
                    self.assertTrue(golden.erases_audio(name, heard, silent))
                    self.assertFalse(golden.erases_audio(name, silent, heard))
                    self.assertFalse(golden.erases_audio(name, silent, silent))
                    self.assertFalse(golden.erases_audio(name, heard, heard))
                    self.assertFalse(golden.erases_audio(name, Path(directory) / "none", silent))
            self.assertFalse(golden.erases_audio("gdi-32", heard, silent))
        for suite, line in golden.NO_ENDPOINT.items():
            self.assertTrue((root / "cases" / f"{suite}.txt").is_file())
        # the job that commits to main asks main's script, so a run of an older commit cannot
        workflow = (root / ".github/workflows/windows.yml").read_text()
        self.assertIn('python3 "$M/runner/golden.py" erases', workflow)

    def check_probe_png(self, data, width, height):
        """The PNG representation written and read by probes/golden.py."""
        self.assertTrue(data.startswith(b"\x89PNG\r\n\x1a\n"))
        self.assertGreater(width, 0)
        self.assertGreater(height, 0)
        i, chunks, idat = 8, [], []
        while i < len(data):
            self.assertLessEqual(i + 12, len(data), "truncated PNG chunk")
            size = struct.unpack_from(">I", data, i)[0]
            kind = data[i + 4:i + 8]
            end = i + 12 + size
            self.assertLessEqual(end, len(data), "truncated PNG chunk data")
            body = data[i + 8:i + 8 + size]
            crc = struct.unpack_from(">I", data, i + 8 + size)[0]
            self.assertEqual(zlib.crc32(kind + body), crc, "PNG chunk CRC")
            if kind == b"IHDR":
                self.assertFalse(chunks, "IHDR must occur once, first")
                # png_write emits 8-bit RGB, standard compression/filter
                # methods, no interlace; png_read consumes exactly that.
                self.assertEqual(body, struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
            if kind == b"IDAT":
                idat.append(body)
            chunks.append(kind)
            i = end
            if kind == b"IEND":
                self.assertEqual(size, 0)
                self.assertEqual(i, len(data), "bytes after PNG IEND")
                break
        self.assertTrue(chunks)
        self.assertEqual(chunks[0], b"IHDR")
        self.assertEqual(chunks[-1], b"IEND")
        self.assertTrue(idat)
        first = chunks.index(b"IDAT")
        last = len(chunks) - 1 - chunks[::-1].index(b"IDAT")
        self.assertTrue(all(c == b"IDAT" for c in chunks[first:last + 1]))
        stride = 1 + 3 * width
        expected = stride * height
        stream = zlib.decompressobj()
        raw = stream.decompress(b"".join(idat), expected + 1)
        self.assertEqual(len(raw), expected, "PNG exact decompressed length")
        self.assertTrue(stream.eof, "truncated PNG compressed stream")
        self.assertFalse(stream.unused_data, "trailing compressed bytes")
        self.assertFalse(stream.unconsumed_tail, "unconsumed compressed bytes")
        # png_read treats rows as unfiltered RGB. A changed writer must
        # update the reader too, not silently compare prediction residuals.
        self.assertEqual(raw[::stride], b"\0" * height, "PNG row filter")

    def check_probe_images(self, arch):
        root = Path(__file__).resolve().parents[1]
        spec = importlib.util.spec_from_file_location("probes_golden", root / "probes/golden.py")
        probes = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(probes)
        images = set()
        for log in (root / "golden/probes").glob(f"*-{arch}/stdout.txt"):
            for line in log.read_text(encoding="latin-1").splitlines():
                match = re.fullmatch(r"image (\S+) (\d+) (\d+) \d+", line)
                if not match:
                    continue
                path = log.parent / (match[1] + ".png")
                images.add(path)
                with self.subTest(image=path.relative_to(root)):
                    width, height = int(match[2]), int(match[3])
                    self.check_probe_png(path.read_bytes(), width, height)
                    read_width, read_height, rows = probes.png_read(path)
                    self.assertEqual((read_width, read_height), (width, height))
                    self.assertEqual(len(rows), height)
                    self.assertTrue(all(len(row) == 3 * width for row in rows))
        self.assertTrue(images)
        self.assertEqual(images, set((root / "golden/probes").glob(f"*-{arch}/*.png")))

    def test_x86_probe_images(self):
        self.check_probe_images(32)

    def test_x64_probe_images(self):
        self.check_probe_images(64)

    def test_probe_png_integrity_rejects_corruption(self):
        def chunk(kind, body):
            return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))

        signature = b"\x89PNG\r\n\x1a\n"
        header = chunk(b"IHDR", struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0))
        end = chunk(b"IEND", b"")
        raw = b"\0\x01\x02\x03"
        compressed = zlib.compress(raw)
        good = signature + header + chunk(b"IDAT", compressed) + end
        self.check_probe_png(good, 1, 1)
        # Valid ancillary data and split contiguous IDAT need not be written
        # by today's writer to remain valid for the recorded RGB format.
        split = signature + header + chunk(b"tEXt", b"Comment\0valid") + chunk(b"IDAT", compressed[:2]) + chunk(b"IDAT", compressed[2:]) + end
        self.check_probe_png(split, 1, 1)
        bad_crc = bytearray(good)
        bad_crc[-1] ^= 1
        bad = (
            good.replace(b"\r\n", b"\n"),
            bytes(bad_crc),
            good + b"extra",
            good[:-1],
            signature + header + chunk(b"IDAT", compressed + b"extra") + end,
            signature + header + chunk(b"IDAT", compressed[:-1]) + end,
            signature + header + chunk(b"IDAT", zlib.compress(raw + b"extra")) + end,
            signature + header + chunk(b"IDAT", zlib.compress(b"\x01" + raw[1:])) + end,
        )
        for data in bad:
            with self.assertRaises((AssertionError, zlib.error)):
                self.check_probe_png(data, 1, 1)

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
