"""Run the detached DXC CPU observation with the exact official Windows package."""

import argparse
import hashlib
import io
import json
from pathlib import Path
import re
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
HERE = Path(__file__).resolve()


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


def parse(stdout, arch):
    if len(stdout) > 2048 or not stdout.endswith(b"\n"):
        raise ValueError("unexpected stdout size or framing")
    rows = stdout.decode("ascii").replace("\r\n", "\n").split("\n")[:-1]
    bits = MACHINES[arch][2]
    if (len(rows) != 7 or rows[0] != f"dxc-observation-v1 {bits}"
            or rows[1] != "blob utf16 1 3042" or rows[-1] != "done"):
        raise ValueError("invalid independent DXC receipt")
    fields = []
    for i, line in enumerate((rows[2], rows[5]), 1):
        match = re.fullmatch(rf"pdb v{i} sources 1 entry main target ps_6_0 full ([01])", line)
        if not match:
            raise ValueError("missing or invalid PDB facts")
        fields.append({"interface": f"v{i}", "source_count": 1, "entry": "main",
                       "target": "ps_6_0", "full_pdb": match[1] == "1"})
    metadata = re.fullmatch(r"pdb v1 metadata (\d+) (\d+) (\d+) (\d+) (\d+) (\d+)", rows[3])
    if not metadata or not all(0 < int(x) <= 64 for x in metadata.groups()[:4]) or int(metadata[5]) == 0:
        raise ValueError("missing checked v1 source, argument, version or hash metadata")
    if rows[4] != "pdb v1 unsupported 80004001":
        raise ValueError("missing explicit E_NOTIMPL checks for five legacy methods")
    return {"legacy_counts_and_version": list(map(int, metadata.groups())),
            "legacy_mutators_hresult": "80004001", "arch_bits": bits, "utf16": {"length": 1, "first_code_unit": 0x3042}, "pdb": fields}


class SelfCheck(unittest.TestCase):
    raw = (b"dxc-observation-v1 64\nblob utf16 1 3042\n"
           b"pdb v1 sources 1 entry main target ps_6_0 full 0\n"
           b"pdb v1 metadata 2 10 5 1 1 10\npdb v1 unsupported 80004001\n"
           b"pdb v2 sources 1 entry main target ps_6_0 full 1\ndone\n")

    def test_exact_receipt(self):
        self.assertEqual(parse(self.raw, "x64")["pdb"][1]["full_pdb"], True)
        for bad in (self.raw[:-1], self.raw.replace(b"v1 64", b"v1 32"),
                    self.raw.replace(b"3042", b"3041"), self.raw.replace(b"pdb v2", b"pdb v1")):
            with self.assertRaises(ValueError):
                parse(bad, "x64")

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
        source = HERE.parents[2] / "tests/dxc_observe.cpp"
        with tempfile.TemporaryDirectory(dir=root) as output:
            exe = Path(output) / "dxc-observe.exe"
            subprocess.run(["cl", "/nologo", "/std:c++17", "/W4", "/WX", "/EHsc",
                            f"/I{root}", f"/Fe:{exe}", str(source), "oleaut32.lib"],
                           cwd=output, check=True, timeout=35)
            verify_pe(exe.read_bytes(), args.arch, dll=False)
            result = subprocess.run([str(exe), str(root / "dxil.dll"), str(root / "dxcompiler.dll")],
                                    cwd=output, capture_output=True, check=False, timeout=25)
            if result.returncode or result.stderr:
                raise ValueError(f"DXC probe failed ({result.returncode}): {result.stderr.decode('ascii', errors='replace')[:300]}")
            row = parse(result.stdout, args.arch)
            row.update({"pin": PIN, "archive_sha256": DIGEST, "dll_sha256": hashes,
                        "stdout_sha256": sha(result.stdout)})
            print("dxc_cpu_observation " + json.dumps(row, sort_keys=True))


if __name__ == "__main__":
    main()
