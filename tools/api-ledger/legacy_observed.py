"""Match reviewed legacy inputs to same-source Windows recordings by case."""

import hashlib
import re
import subprocess



RETURN = {
    "glerr": r"glerr(?: [0-9a-fA-F]+){1,8}",
    "glcur": r"glcur [012] [012]",
    "glrelease": r"glrelease [01] [01]",
}
BLITS = {
    "ddblt": "directdraw:IDirectDrawSurface7.Blt",
    "ddcolor": "directdraw:IDirectDrawSurface7.Blt",
    "ddfast": "directdraw:IDirectDrawSurface7.BltFast",
}


def source_digest(path, cases, sources):
    h = hashlib.sha256()
    for name, raw in [(path, cases), *sorted(sources.items())]:
        h.update(name.rsplit("/", 1)[-1].encode() + b"\0" + raw)
    return h.hexdigest()


def blocks(text, *, inputs):
    cases = {}
    current = None
    closed = False
    for i, line in enumerate(text.splitlines(), 1):
        if not line or line.startswith("#"):
            continue
        if closed:
            raise ValueError("case rows after done")
        if line.startswith("case "):
            if current is not None and inputs:
                raise ValueError("case without end")
            name = line.split()[1]
            if name in cases:
                raise ValueError("duplicate case")
            current = cases.setdefault(name, [])
        elif line == "end" and inputs:
            if current is None:
                raise ValueError("end without case")
            current = None
        elif line == "done":
            if current is not None and inputs:
                raise ValueError("done within a case")
            closed, current = True, None
        elif current is not None:
            current.append((i, line))
    if (inputs and current is not None) or (not inputs and not closed):
        raise ValueError("incomplete case recording")
    return {name: ([] if any(line.startswith("bad line ") for _, line in rows) else rows)
            for name, rows in cases.items()}


def match(suite, cmds, rows, declared):
    wanted = {item[0]: (item[2], op) for item in declared for n, op in cmds if n == item[2]}
    if suite == "ddraw":
        calls = [BLITS[cmd.split()[0]] for _, cmd in cmds if cmd.split()[0] in BLITS]
        returns = [(line, value) for line, value in rows if re.fullmatch(r"ret [0-9a-fA-F]{8}", value)]
        if len(calls) != len(returns):
            return
        for key, (line, value) in zip(calls, returns):
            if key in wanted:
                yield key, line, value
    elif suite == "d3d7":
        count = sum(cmd.split()[0] == "d3ddev" for _, cmd in cmds)
        returns = [(n, v) for n, v in rows if re.fullmatch(r"d3ddev (?:ok|hr [0-9a-fA-F]{8})", v)]
        if count == len(returns) == len(wanted) == 1:
            yield next(iter(wanted)), *returns[0]
    else:
        for key, (_, command) in wanted.items():
            op = command.split()[0]
            count = sum(cmd.split()[0] == op for _, cmd in cmds)
            returns = [(n, v) for n, v in rows if re.fullmatch(RETURN[op], v)]
            if count and count == len(returns):
                yield key, *returns[0]


def collect(suite, path, raw, declarations, read, sources):
    inputs = blocks(raw.decode("utf8"), inputs=True)
    digest = source_digest(path, raw, sources)
    found, provenance = {}, []
    declared = {}
    for item in declarations:
        declared.setdefault(item[1], []).append(item)
    for arch in ("32",):
        base = f"golden/{suite}-{arch}"
        try:
            stamp = read(f"{base}/src").strip().decode("ascii")
            status = read(f"{base}/exit").strip()
            output = read(f"{base}/stdout.txt").decode("utf8")
            if stamp != digest or status != b"0" or output.splitlines()[:1] != [f"kikizake {suite}"]:
                raise ValueError("source, exit or suite mismatch")
            observed = blocks(output, inputs=False)
            if list(observed) != list(inputs):
                raise ValueError("case order mismatch")
        except (ValueError, UnicodeError, subprocess.CalledProcessError, FileNotFoundError, KeyError) as err:
            provenance.append((suite, arch, "unverified", str(err)))
            continue
        provenance.append((suite, arch, "same source", digest))
        for case, items in declared.items():
            for key, n, value in match(suite, inputs[case], observed[case], items):
                found.setdefault((key, arch), (case, f"{base}/stdout.txt#L{n}", value))
    return found, provenance
