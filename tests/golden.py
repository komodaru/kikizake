"""Check reference provenance with a miniature runner and recording."""
import importlib.util
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import textwrap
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

    def test_promote_uses_current_main_policy_and_complete_package_lease(self):
        root = Path(__file__).resolve().parents[1]
        source = root / "runner/golden.py"
        spec = importlib.util.spec_from_file_location("runner_golden", source)
        golden = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(golden)
        for suite, marker in golden.NO_ENDPOINT.items():
            for bits in (32, 64):
                name = f"{suite}-{bits}"
                with self.subTest(name=name), TemporaryDirectory() as directory:
                    complete = Path(directory)
                    # "run" is outside the current-main checkout, as in the workflow.
                    main, staged = complete / "main", complete / "staged"
                    main.mkdir()
                    staged.mkdir()
                    (main / "runner").mkdir()
                    (main / "runner/golden.py").write_bytes(source.read_bytes())
                    (main / "runner/build.sh").write_text("runner v1\n")
                    (main / "cases").mkdir()
                    (main / "cases" / f"{suite}.txt").write_text("case sample\nend\n")
                    recorded = main / "golden" / name
                    recorded.mkdir(parents=True)
                    def git(*args):
                        return subprocess.run(["git", *args], cwd=main, capture_output=True, text=True, check=True).stdout.strip()
                    git("init", "-q")
                    def commit(message):
                        git("add", ".")
                        git("-c", "user.name=Test", "-c", "user.email=test@example.invalid", "commit", "-qm", message)
                        return git("rev-parse", "HEAD")
                    golden.ROOT = str(main)
                    golden.GOLDEN = str(main / "golden")
                    def answer(path, line, digest=None, exit_code=0):
                        (path / "stdout.txt").write_text(f"kikizake {suite}\ncase sample\n{line}\ndone\n")
                        (path / "exit").write_text(f"{exit_code}\n")
                        (path / "src").write_text((digest or golden.src_hash(name)) + "\n")
                    def package(path):
                        return {f.name: f.read_bytes() for f in path.iterdir()}
                    def cli(capture):
                        p = subprocess.run(
                            [sys.executable, "-B", str(main / "runner/golden.py"), "promote", name, str(staged), capture],
                            capture_output=True, text=True, check=True,
                        )
                        return int(p.stdout.strip())
                    answer(recorded, "positive native answer")
                    capture = commit("run begins with positive record")
                    positive = package(recorded)
                    # A stale run that had no audio guard can stage a silent
                    # answer even when the original/current golden is the same.
                    answer(staged, marker)
                    self.assertEqual(cli(capture), golden.Promotion.AUDIO_ENDPOINT)
                    self.assertEqual(package(recorded), positive)

                    # Same source, but newer observed record: the old importer
                    # would overwrite it even when it too has audio.
                    answer(staged, "older positive result")
                    answer(recorded, "newer positive result")
                    newer = commit("newer evidence arrives during the run")
                    preserved = package(recorded)
                    self.assertEqual(cli(capture), golden.Promotion.CHANGED_RECORD)
                    self.assertEqual(package(recorded), preserved)
                    # The lease also covers changes that aren't in stdout.
                    (recorded / "exit").write_text("139\n")
                    exit_change = commit("newer exit status")
                    before = package(recorded)
                    self.assertEqual(cli(newer), golden.Promotion.CHANGED_RECORD)
                    self.assertEqual(package(recorded), before)

                    # A stale runner source must never be restamped.
                    (main / "runner/build.sh").write_text("runner v2\n")
                    current = commit("runner changes while measurement is staged")
                    self.assertEqual(cli(exit_change), golden.Promotion.STALE_SOURCE)
                    self.assertEqual(package(recorded), before)

                    # A current complete positive result is accepted exactly.
                    answer(staged, "current positive result")
                    self.assertEqual(cli(current), golden.Promotion.COPIED)
                    self.assertEqual(package(recorded), package(staged))
                    current = commit("valid promoted result")
                    before = package(recorded)
                    (staged / "extra").write_text("unexpected file")
                    self.assertNotEqual(subprocess.run(
                        [sys.executable, "-B", str(main / "runner/golden.py"), "promote", name, str(staged), current],
                        capture_output=True,
                    ).returncode, 0)
                    self.assertEqual(package(recorded), before)
                    (staged / "extra").unlink()
                    (staged / "stdout.txt").write_text("malformed measurement\n")
                    self.assertNotEqual(subprocess.run(
                        [sys.executable, "-B", str(main / "runner/golden.py"), "promote", name, str(staged), current],
                        capture_output=True,
                    ).returncode, 0)
                    self.assertEqual(package(recorded), before)
                    # A missing commit or corrupt lookup is not authorization.
                    self.assertNotEqual(subprocess.run(
                        [sys.executable, "-B", str(main / "runner/golden.py"), "promote", name, str(staged), "0" * 40],
                        capture_output=True,
                    ).returncode, 0)
                    self.assertEqual(package(recorded), before)

                    # A local change since the detached checkout also
                    # prevents copying. The committed lease alone is not enough.
                    answer(staged, "new positive staged result")
                    (recorded / "stdout.txt").write_text("uncommitted newer result")
                    uncommitted = package(recorded)
                    self.assertEqual(cli(current), golden.Promotion.CHANGED_RECORD)
                    self.assertEqual(package(recorded), uncommitted)
                    for f, data in before.items():
                        (recorded / f).write_bytes(data)

                    # Deletion/creation are changes to the entire package
                    # even if the source digest is still identical.
                    shutil.rmtree(recorded)
                    deleted = commit("package deleted on main")
                    self.assertEqual(cli(current), golden.Promotion.CHANGED_RECORD)
                    self.assertFalse(recorded.exists())
                    self.assertEqual(cli(deleted), golden.Promotion.COPIED)
                    self.assertEqual(package(recorded), package(staged))
                    self.assertEqual(cli(deleted), golden.Promotion.CHANGED_RECORD)
                    added = commit("new package added on main")
                    before = package(recorded)
                    answer(staged, "old answer from before the package existed")
                    self.assertEqual(cli(deleted), golden.Promotion.CHANGED_RECORD)
                    self.assertEqual(package(recorded), before)
                    # A non-directory package is malformed, not absent.
                    shutil.rmtree(recorded)
                    recorded.write_text("not a golden tree")
                    invalid = commit("malformed package")
                    self.assertNotEqual(subprocess.run(
                        [sys.executable, "-B", str(main / "runner/golden.py"), "promote", name, str(staged), invalid],
                        capture_output=True,
                    ).returncode, 0)
                    self.assertEqual(recorded.read_text(), "not a golden tree")

                    # A valid non-audio package can still be recorded using
                    # the same promotion path; audio markers have no meaning
                    # for an unrelated suite.
                    other = main / "golden/gdi-32"
                    (main / "cases/gdi.txt").write_text("case sample\nend\n")
                    nonaudio = commit("register non-audio suite")
                    (staged / "stdout.txt").write_text("kikizake gdi\ncase sample\nnodev\ndone\n")
                    (staged / "src").write_text(golden.src_hash("gdi-32") + "\n")
                    result = subprocess.run(
                        [sys.executable, "-B", str(main / "runner/golden.py"), "promote", "gdi-32", str(staged), nonaudio],
                        capture_output=True, text=True, check=True,
                    )
                    self.assertEqual(int(result.stdout.strip()), golden.Promotion.COPIED)
                    self.assertEqual(package(other), package(staged))

    def test_promote_workflow_rejects_missing_failed_and_malformed_guard(self):
        root = Path(__file__).resolve().parents[1]
        workflow = (root / ".github/workflows/windows.yml").read_text()
        # Exercise the actual dispatch loop, not just a string-presence test.
        begin = workflow.index("            while read -r n; do")
        end = workflow.index('            done < "$RUNNER_TEMP/imported"', begin)
        loop = textwrap.dedent(workflow[begin:end] + '            done < "$RUNNER_TEMP/imported"\n')
        with TemporaryDirectory() as directory:
            temp = Path(directory)
            main = temp / "main"
            (main / "runner").mkdir(parents=True)
            recorded = main / "golden/dsound-32"
            recorded.mkdir(parents=True)
            (recorded / "stdout.txt").write_text("newer")
            staged = temp / "golden/dsound-32"
            staged.mkdir(parents=True)
            (staged / "stdout.txt").write_text("stale")
            (temp / "imported").write_text("dsound-32\n")
            env = dict(os.environ, M=str(main), RUNNER_TEMP=str(temp), GITHUB_SHA="1" * 40)
            cases = [
                (None, False),
                ('raise RuntimeError("failed guard")\n', False),
                ('print(0); raise SystemExit(1)\n', False),
                ('print("unknown")\n', False),
                ('print("0\\n1")\n', False),
                ('print(1)\n', True),
                ('print(2)\n', True),
                ('print(3)\n', True),
                ('print(0)\n', True),
            ]
            for program, valid in cases:
                script = main / "runner/golden.py"
                if program is None:
                    script.unlink(missing_ok=True)
                else:
                    script.write_text(program)
                result = subprocess.run(["bash", "-e", "-c", "took=\n" + loop], cwd=temp, env=env, capture_output=True)
                self.assertEqual(result.returncode == 0, valid, program)
                self.assertEqual((recorded / "stdout.txt").read_text(), "newer")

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
