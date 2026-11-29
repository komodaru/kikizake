from pathlib import Path
import re
import sys


def read(path):
    text = Path(path).read_text(encoding="utf-8", errors="replace")
    start = text.index("kikizake blend\n")
    end = text.index("\ndone\n", start) + len("\ndone\n")
    return re.findall(r"^case (\S+)\n(.*?)(?=^case |^done|\Z)", text[start:end], re.M | re.S)


traced, *plain = map(read, sys.argv[1:])
assert len(traced) == 1145
assert all([name for name, _ in traced] == [name for name, _ in run] for run in plain)
bad = [name for i, (name, body) in enumerate(traced) if not any(run[i][1] == body for run in plain)]
print(f"{len(traced) - len(bad)}/{len(traced)} complete cases match plain Windows runs")
for name in bad:
    print(name)
raise SystemExit(bool(bad))
