"""Run the native DXC integration tests with the exact official Windows package."""

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import unittest
from urllib.request import urlopen
import zipfile


PIN = "v1.10.2611"
SIZE = 32_522_444
DIGEST = "c3a3a2ae487b80907671eb2b141749a875fe316f50de228d1bf20eb96374f113"
URL = f"https://github.com/microsoft/DirectXShaderCompiler/releases/download/{PIN}/dxc_2026_11_26.zip"
MACHINES = {"x86": (0x014c, 0x010b, 32), "x64": (0x8664, 0x020b, 64)}
ROOT = Path(__file__).resolve().parents[2]
TARGETS = {"x86": "i686-pc-windows-msvc", "x64": "x86_64-pc-windows-msvc"}
TESTS = {
    "windows_dxc_api": "dxc_compiler3_compile_returns_a_successful_object_blob",
    "windows_dxc_utils_api": "dxc_utils_create_and_convert_encoded_blobs",
    "windows_dxc_pdb_api": "dxc_pdb_utils2_reads_compiler_metadata",
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def verify_pe(data, arch, dll):
    if len(data) < 64 or data[:2] != b"MZ":
        raise ValueError("not a PE file")
    offset, = struct.unpack_from("<I", data, 0x3c)
    if offset < 64 or offset > len(data) - 26 or data[offset:offset + 4] != b"PE\0\0":
        raise ValueError("invalid PE header offset/signature")
    machine, sections, _, _, _, optional_size, flags = struct.unpack_from("<HHIIIHH", data, offset + 4)
    magic, = struct.unpack_from("<H", data, offset + 24)
    if (not sections or optional_size < 2 or offset + 24 + optional_size > len(data)
            or (machine, magic) != MACHINES[arch][:2] or bool(flags & 0x2000) != dll):
        raise ValueError("wrong PE architecture or image type")


def member(archive, wanted, cap):
    folded = [x for x in archive.infolist() if x.filename.casefold() == wanted.casefold()]
    if (len(folded) != 1 or folded[0].filename != wanted or folded[0].is_dir()
            or not 0 < folded[0].file_size <= cap):
        raise ValueError(f"missing, duplicate or oversized pinned entry: {wanted}")
    return archive.read(folded[0])


def unpack(data, arch, root):
    # The archive is not even opened until the pinned size and digest match.
    if len(data) != SIZE or sha(data) != DIGEST:
        raise ValueError("DXC archive did not match pinned size and checksum")
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        header = member(archive, "inc/dxcapi.h", 1 << 20)
        binaries = {name: member(archive, f"bin/{arch}/{name}", 64 << 20)
                    for name in ("dxcompiler.dll", "dxil.dll")}
    for name, image in binaries.items():
        verify_pe(image, arch, dll=True)
        (root / name).write_bytes(image)
    (root / "dxcapi.h").write_bytes(header)
    return {name: sha(image) for name, image in binaries.items()}



class SelfCheck(unittest.TestCase):
    def test_explicit_machine_check(self):
        data = bytearray(96)
        data[:2], data[64:68] = b"MZ", b"PE\0\0"
        struct.pack_into("<I", data, 60, 64)
        struct.pack_into("<HHIIIHHH", data, 68, 0x014c, 1, 0, 0, 0, 2, 0x2000, 0x010b)
        verify_pe(data, "x86", True)
        for arch, dll in (("x64", True), ("x86", False)):
            with self.assertRaises(ValueError):
                verify_pe(data, arch, dll)

    def test_no_case_alias_or_bad_digest(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(ValueError):
                unpack(b"not the expected download", "x64", Path(tmp))
        buffer = io.BytesIO()
        with zipfile.ZipFile(buffer, "w") as archive:
            archive.writestr("bin/x64/dxil.dll", b"test")
            archive.writestr("bin/x64/DXIL.dll", b"case alias")
        with zipfile.ZipFile(buffer) as archive:
            with self.assertRaises(ValueError):
                member(archive, "bin/x64/dxil.dll", 32)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("arch", choices=tuple(MACHINES))
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="kikizake-dxc-") as directory:
        root = Path(directory).resolve()
        with urlopen(URL, timeout=40) as response:
            data = response.read(SIZE + 1)
        hashes = unpack(data, args.arch, root)
        source = ROOT / "tests/dxc_observe.cpp"
        triple = TARGETS[args.arch]
        subprocess.run(["rustup", "target", "add", triple], cwd=ROOT, check=True, timeout=120)
        with tempfile.TemporaryDirectory(dir=root) as output:
            exe = Path(output) / "dxc-observe.exe"
            subprocess.run(["cl", "/nologo", "/std:c++17", "/W4", "/WX", "/EHsc",
                            f"/I{root}", f"/Fe:{exe}", str(source), "oleaut32.lib"],
                           cwd=output, check=True, timeout=35)
            verify_pe(exe.read_bytes(), args.arch, dll=False)
            env = dict(os.environ, KZ_DXC_PROBE=str(exe), KZ_DXIL=str(root / "dxil.dll"),
                       KZ_DXCOMPILER=str(root / "dxcompiler.dll"))
            for source, name in TESTS.items():
                test = Path(output) / (source + ".exe")
                subprocess.run(["rustc", "--edition=2024", "--test", "--target", triple,
                                "-o", str(test), f"tests/{source}.rs"],
                               cwd=ROOT, check=True, timeout=35)
                verify_pe(test.read_bytes(), args.arch, dll=False)
                listed = subprocess.check_output([str(test), "--list", "--format", "terse"],
                                                 cwd=output, env=env, timeout=15, text=True)
                if listed.splitlines() != [f"{name}: test"]:
                    raise ValueError(f"unexpected native test inventory for {source}: {listed[:300]}")
                subprocess.run([str(test), name, "--exact", "--nocapture"], cwd=output, env=env,
                               check=True, timeout=25)
            print("dxc_native_tests " + json.dumps({
                "arch_bits": MACHINES[args.arch][2], "pin": PIN, "archive_sha256": DIGEST,
                "dll_sha256": hashes, "passed": list(TESTS.values()),
            }, sort_keys=True))


if __name__ == "__main__":
    main()
