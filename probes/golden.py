#!/usr/bin/env python3
"""Windows' answers to the probes kept in the repository (golden/probes), so an implementation
is checked against them locally and in CI without running Windows each time.

    golden.py import <windows out dir> [probe ...]   run.sh output on Windows -> golden/probes/
    golden.py stale [exe dir]                         probes whose golden is missing or older
                                                      than their source (prints names; exit 0)
    golden.py expand <out dir>                        golden/probes/ -> run.sh's layout with
                                                      pictures inline (what compare.py reads)
    golden.py src <probe>                             the sha256 of the probe's sources here

golden/probes/<probe>/ holds stdout.txt (an "image" line's rows go to <name>.png beside it),
exit, and src: the sha256 of the probe's sources, so a changed probe shows up as stale.

The hash input is the same file set masu (github.com/a-kaibu/masu, tests/winref) recorded these
answers with, basename and content of each: the probe's .c, its <name>_data.h and <name>.rc when
it has them, probe.h, fpu53.c, ja.manifest, ja.rc and the build script. The build script here
differs from masu's only in what it leaves out (masu's own host tests and replay builders) and in
where the sources sit, so the answers migrated once, rekeyed, without a fresh Windows run.
"""
import hashlib
import os
import re
import struct
import sys
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
GOLDEN = os.path.join(HERE, os.pardir, "golden", "probes")
# what every probe exe is built with (build.sh)
COMMON = ["probe.h", "fpu53.c", "ja.manifest", "ja.rc", "build.sh"]


def sources(probe):
    base = re.sub(r"-(32|64)$", "", probe)
    main = os.path.join(HERE, "src", base + ".c")
    # (a probe's data header, e.g. imaging_data.h)
    # (and its own resources, e.g. res.rc)
    extra = [os.path.join(HERE, "src", base + x) for x in ("_data.h", ".rc")]
    return [main] + [f for f in extra if os.path.exists(f)] + [os.path.join(HERE, f) for f in COMMON]


def src_hash(probe):
    h = hashlib.sha256()
    for f in sources(probe):
        if os.path.exists(f):
            b = open(f, "rb").read()
            h.update(os.path.basename(f).encode() + b"\0" + b)
    return h.hexdigest()


def png_write(path, w, h, rows):
    raw = b"".join(b"\0" + r for r in rows)
    chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def png_read(path):
    """8-bit RGB PNGs as png_write makes them (filter 0 rows) -> (w, h, rows)."""
    with open(path, "rb") as f:
        d = f.read()
    i, idat, w, h = 8, b"", 0, 0
    while i < len(d):
        n = struct.unpack(">I", d[i:i + 4])[0]
        t, c = d[i + 4:i + 8], d[i + 8:i + 8 + n]
        if t == b"IHDR":
            w, h = struct.unpack(">II", c[:8])
        elif t == b"IDAT":
            idat += c
        i += 12 + n
    raw = zlib.decompress(idat)
    return w, h, [raw[y * (3 * w + 1) + 1:(y + 1) * (3 * w + 1)] for y in range(h)]


def read(path):
    return open(path).read().strip() if os.path.exists(path) else None


def flaky(run, out, probe):
    """Whether Windows' run of an unchanged probe failed where its answer had exited 0: the
    runner's own trouble (WARP crashed d3d9state-32 once, exit 139, and the half answer broke
    the consumer's golden tests), so the answer stays; a changed probe takes what Windows says"""
    new = read(os.path.join(run, "exit"))
    if new == "0" or read(os.path.join(out, "exit")) != "0" or read(os.path.join(out, "src")) != src_hash(probe):
        return False
    print(f"{probe}: exit {new} on Windows with the same sources, the answer kept", file=sys.stderr)
    return True


def import_(src, only):
    for probe in sorted(os.listdir(src)):
        d = os.path.join(src, probe)
        # (.plan: run.sh's list of what it meant to run, not a probe)
        if not os.path.isdir(d) or probe.startswith("."):
            continue
        if only and probe not in only:
            continue
        out = os.path.join(GOLDEN, probe)
        if flaky(d, out, probe):
            continue
        os.makedirs(out, exist_ok=True)
        for f in os.listdir(out):
            os.remove(os.path.join(out, f))
        lines = open(os.path.join(d, "stdout.txt"), encoding="latin-1").read().splitlines()
        keep, i = [], 0
        while i < len(lines):
            m = re.match(r"image (\S+) (\d+) (\d+) (\d+)$", lines[i])
            keep.append(lines[i])
            if m:
                w, h = int(m[2]), int(m[3])
                rows = [bytes.fromhex(r) for r in lines[i + 1:i + 1 + h]]
                png_write(os.path.join(out, m[1] + ".png"), w, h, rows)
                i += 1 + h
            else:
                i += 1
        open(os.path.join(out, "stdout.txt"), "w", encoding="latin-1", newline="\n").write("".join(l + "\n" for l in keep))
        ex = os.path.join(d, "exit")
        open(os.path.join(out, "exit"), "w").write(open(ex).read().strip() + "\n" if os.path.exists(ex) else "?\n")
        open(os.path.join(out, "src"), "w").write(src_hash(probe) + "\n")
        print(probe)


def expand(dst):
    dirs = {p: os.path.join(GOLDEN, p) for p in sorted(os.listdir(GOLDEN))}
    for probe, g in dirs.items():
        if not os.path.isdir(g):
            continue
        o = os.path.join(dst, probe)
        os.makedirs(o, exist_ok=True)
        out = []
        for l in open(os.path.join(g, "stdout.txt"), encoding="latin-1").read().splitlines():
            out.append(l)
            m = re.match(r"image (\S+) (\d+) (\d+) (\d+)$", l)
            if m:
                _, _, rows = png_read(os.path.join(g, m[1] + ".png"))
                out.extend(r.hex() for r in rows)
        open(os.path.join(o, "stdout.txt"), "w", encoding="latin-1", newline="\n").write("".join(l + "\n" for l in out))
        open(os.path.join(o, "exit"), "w").write(open(os.path.join(g, "exit")).read())


def stale(exe_dir):
    if exe_dir:
        probes = sorted(f[:-4] for f in os.listdir(exe_dir) if f.endswith(".exe"))
    else:
        probes = sorted(p for p in os.listdir(GOLDEN) if re.match(r".*-(32|64)$", p))
    for p in probes:
        f = os.path.join(GOLDEN, p, "src")
        if not os.path.exists(f) or open(f).read().strip() != src_hash(p):
            print(p)


if __name__ == "__main__":
    a = sys.argv[1:]
    if a[:1] == ["import"]:
        import_(a[1], set(a[2:]))
    elif a[:1] == ["expand"]:
        expand(a[1])
    elif a[:1] == ["src"] and len(a) == 2:
        print(src_hash(a[1]))
    elif a[:1] == ["stale"]:
        stale(a[1] if len(a) > 1 else None)
    else:
        sys.exit(__doc__)
