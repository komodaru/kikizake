"""Lem's OCaml writes a module's own members with the module's name, which OCaml does not know
until the module ends: take the name away inside it.  own_names.py <file.ml>..."""
import re
import sys

for name in sys.argv[1:]:
    inside, lines = None, []
    with open(name) as source:
        for line in source:
            if start := re.match(r"module (\w+) = struct", line):
                inside = start[1]
            elif re.match(r"end\b", line):
                inside = None
            if inside:
                line = re.sub(rf"\b{inside}\.(?=[\w(])", "", line)
            lines.append(line)
    with open(name, "w") as out:
        out.writelines(lines)
