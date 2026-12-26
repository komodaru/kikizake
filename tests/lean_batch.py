"""Smoke-test the actual Lean executable's bounded wire protocol."""
import struct
import subprocess
import sys


def frame(name, arity, rows, data=b""):
    return struct.pack("<HHI", len(name), arity, rows) + name + data


def run(data):
    return subprocess.run(
        [sys.argv[1], "--binary"], input=data, capture_output=True, timeout=10,
        check=False,
    )


name = b"gl.control_index"
good = frame(name, 5, 2, struct.pack("<10q", 2, 3, 4, 5, 6, 0, 0, 0, 0, 0))
outside = frame(name, 0, 1)
result = run(good + outside)
assert result.returncode == 0, result.stderr
assert result.stdout == struct.pack("<HqHqH", 1, 29, 1, 0, 65535), result.stdout
empty = run(b"")
assert empty.returncode == 0 and empty.stdout == b"", empty
for malformed in [
    b"\x01",
    frame(b"", 0, 1),
    frame(b"\xff", 0, 1),
    frame(b"missing", 0, 1),
    frame(name, 0, 0),
    frame(name, 0, 4097),
    frame(name, 65535, 4096),
    good[:-1],
]:
    result = run(malformed)
    assert result.returncode != 0, (malformed, result.stdout)
