"""Menu attachment, item count, frame size and WM_SIZE in menubar-32."""

from hashlib import sha256


SOURCE = "e5cbca0e083dfd771381fbdf4bd6d493f90fae3c813adf2e82e69cb2b2b8a422"
_TEXT = "7e393990010f85aa777bd9fb0840cac3211ef3ea6115ea2029cfb17791769fc9"
_RECORD = "6b072612bd0e52b9fd4773b565e4eed15bb0631237157a1c871b4810fab01467"

# The immediately preceding operation changes the observed menu, geometry
# or notification count. Its return value is not printed by the probe.
CHANGES = (
    (41, "CreateWindowExA"), (45, "CreateWindowExA"), (47, "AppendMenuA"),
    (49, "DrawMenuBar"), (51, "DeleteMenu"), (53, "DrawMenuBar"),
    (55, "SetWindowPos"), (60, "CreateWindowExA"), (63, "SetMenu"),
    (65, "SetMenu"), (67, "SetMenu"), (69, "SetMenu"),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed menubar source")
    if [n for n, _ in output] != list(range(1, 13)):
        raise ValueError("incomplete menubar recording")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _RECORD:
        raise ValueError("changed menubar observations")

    lines = source.splitlines()
    rows = []
    for (site, api), (ln, text) in zip(CHANGES, output, strict=True):
        label, result = text.split(": ", 1)
        if api + "(" not in lines[site - 1] or not lines[site].strip().startswith(f'show("{label}",'):
            raise ValueError(f"unexpected menu transition at {ln}")
        rows.append((api, site, ln, text))
        # Cite the distinct show calls for comparisons involving the frame.
        for query in ("GetWindowRect", "GetClientRect", "AdjustWindowRectEx", "GetMenu"):
            rows.append((query, site + 1, ln, text))
        if result.startswith("menu 1 "):
            rows.append(("GetMenuItemCount", site + 1, ln, text))
    return rows
