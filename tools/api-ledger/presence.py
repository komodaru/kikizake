"""Declared test presence from reviewed case operations, separate from execution."""

from collections import defaultdict


def call_expectations(text):
    calls = defaultdict(set)
    for raw in text.splitlines():
        fields = raw.split()
        if not fields or fields[0].startswith("#"):
            continue
        op, symbol, *_ = fields
        if symbol != "-":
            calls[op].add(symbol)
    return calls


def declarations(text, bindings, calls):
    case = None
    pending = []
    for line, raw in enumerate(text.splitlines(), 1):
        value = raw.strip()
        fields = value.split()
        if not fields or fields[0].startswith("#"):
            continue
        op = fields[0]
        if op == "case":
            case, pending = fields[1], []
        elif op == "end":
            yield from pending
            case, pending = None, []
        elif op == "done":
            case, pending = None, []
        elif case is not None:
            symbols = set(calls.get(op, ()))
            for rule in bindings:
                prefix, _, apis = rule[:3]
                if value == prefix or value.startswith(prefix + " "):
                    symbols.update(apis.split())
            for symbol in sorted(symbols):
                pending.append((symbol, case, line))


def collect(root, cat, bindings):
    suites = {
        line.strip()
        for line in (root / "spec/calls-suites.txt").read_text(encoding="utf8").splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    }
    calls = call_expectations((root / "spec/calls.txt").read_text(encoding="utf8"))
    present, unmapped = {}, {}
    for suite in sorted(suites | set(bindings)):
        path = f"cases/{suite}.txt"
        text = (root / path).read_text(encoding="utf8")
        for symbol, case, line in declarations(text, bindings.get(suite, ()), calls if suite in suites else {}):
            matches = cat.resolve(symbol)
            sample = (case, f"{path}#L{line}")
            if len(matches) == 1:
                present.setdefault(next(iter(matches)), sample)
            else:
                unmapped.setdefault(symbol, ("ambiguous" if matches else "outside inventory", *sample))
    return present, unmapped
