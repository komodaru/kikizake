"""Win32 enumeration and conservative source index. No dependency on spec files."""

import re
from collections import defaultdict


class Catalog:
    def __init__(self, lines):
        self.entries = {}
        self.functions = defaultdict(set)
        self.interfaces = defaultdict(set)
        self.parents = defaultdict(set)
        self.extra = {}
        self.source = defaultdict(dict)
        for line in lines:
            file, kind, ns, typ, name, dll, entry = line.rstrip("\r\n").split("\t")
            if typ != "Apis":
                self.interfaces[typ].add(ns)
            if kind == "base":
                self.parents[ns, typ].add((dll, name))
                continue
            if kind not in ("function", "method"):
                raise ValueError(kind)
            key = ns, typ, name
            if kind == "function":
                self.functions[name].add(key)
                self.functions[entry].add(key)
            value = (file, dll.lower(), entry)
            if key in self.entries and self.entries[key][:3] != value:
                raise ValueError(f"Conflicting definitions for {key}")
            count = self.entries.get(key, (None, None, None, 0))[3]
            self.entries[key] = (*value, count + 1)
        if not self.entries:
            raise ValueError("empty metadata")

    def resolve(self, symbol):
        # Plain function names can collide across namespaces. A fully qualified
        # namespace.name spelling selects that namespace without changing the
        # historical interface_method spelling used for COM methods.
        if "." in symbol:
            owner, _, leaf = symbol.rpartition(".")
            ns_part, _, typ_part = owner.rpartition(".")
            if ns_part and typ_part:
                qualified_method = {
                    (ens, typ, name)
                    for (ens, typ, name) in self.entries
                    if ens == ns_part and typ == typ_part and name == leaf
                }
                if qualified_method:
                    return qualified_method
            qualified = {(ens, typ, name) for (ens, typ, name) in self.entries if ens == owner and name == leaf}
            if qualified:
                return qualified
        typ, sep, name = symbol.partition("_")
        if typ == "ID3D10Blob":
            typ = "ID3DBlob"
        if not sep or typ not in self.interfaces:
            return self.functions.get(symbol, set())
        todo = {(ns, typ) for ns in self.interfaces.get(typ, ())}
        seen = set()
        while todo:
            hits = {(ns, t, name) for ns, t in todo if (ns, t, name) in self.entries}
            if hits:
                return hits
            seen.update(todo)
            todo = set().union(*(self.parents.get(k, set()) for k in todo)) - seen
        return set()

    def record(self, name, mode, path, line, allow_unknown=False):
        keys = self.resolve(name)
        loc = f"{path}#L{line}"
        if len(keys) == 1:
            self.source[next(iter(keys))].setdefault(mode, loc)
        elif keys or allow_unknown:
            self.extra.setdefault(name, ("ambiguous" if keys else "unmapped", loc))

    def scan(self, root):
        for file in sorted((root / "runner").iterdir()):
            if file.suffix not in (".c", ".h") or file.name == "main.c":
                continue
            path = file.relative_to(root).as_posix()
            raw = file.read_text(encoding="utf8")
            for symbol, mode, line in tokens(raw):
                self.record(
                    symbol,
                    mode,
                    path,
                    line,
                    bool(
                        re.fullmatch(r"I[A-Z]\w+_\w+|(?:D3D|D2D|Direct|Gdip|Rtl|gl[A-Z]|wgl[A-Z])\w+", symbol)
                    ),
                )


# Keep newlines and literals intact while discarding C comments.
LEX = re.compile(r"""//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|([A-Za-z_]\w*)\s*(?=\()""", re.S)


def tokens(text):
    pos, line = 0, 1
    pattern = re.compile(
        LEX.pattern + r"|\b(?:ArcTo|Arc|Pie|Chord|ScaleWindowExtEx|ScaleViewportExtEx)\b", re.S
    )
    for match in pattern.finditer(text):
        line += text.count("\n", pos, match.start())
        pos = match.start()
        token = match.group(0)
        if token.rstrip() in ("D2D1_COLOR_F", "D3DDECL_END"):
            continue
        if match[1]:
            yield match[1], "call", line
        elif token in ("Arc", "ArcTo", "Chord", "Pie", "ScaleWindowExtEx", "ScaleViewportExtEx"):
            yield token, "pointer", line
        elif token.startswith('"') and re.fullmatch(r'"\w+"', token):
            # Only dynamic API families or explicit lookup sites. Never a runtime claim.
            prefix = text[max(0, pos - 110) : pos]
            if re.search(r"GetProcAddress\([^;\n]*,\s*$|(?:d2fn|glf|nt)\(\s*$", prefix) or re.match(
                r'"(?:gl[A-Z]|wgl[A-Z]|Rtl|D3D|Direct3D|D2D1|DWrite|CreateDXGI|Gdip|D3DX|towupper|towlower)',
                token,
            ):
                yield token[1:-1], "lookup", line
