"""Only bind the GDI+ status or output fields actually printed by each call."""

import re


SOURCE = "e0d01dbcdde75f4406f769c9079404e8e15c6b4aaf7d2d201d956cad88763b2c"
F = r"-?\d+\.\d{3}"
PATH = (r": 0 center " + F + " " + F + r" rect(?: -?\d+\.\d){4} color [0-9a-f]{8}"
        r" type \d+ wrap \d+ surround \d+ got 0 \d+ [0-9a-f]{8}")
GETTERS = ((289, "GetPathGradientCenterPoint"), (290, "GetPathGradientRect"),
           (291, "GetPathGradientCenterColor"), (292, "GetBrushType"),
           (293, "GetPathGradientWrapMode"), (295, "GetPathGradientSurroundColorCount"),
           (298, "GetPathGradientSurroundColorsWithCount"))

# stdout line, complete shape of the answer, and actual call sites (excluding prototypes).
FIELDS = (
    (1, r"hatch -1: \d+", (126, "CreateHatchBrush")),
    (108, r"hatch 53: \d+", (126, "CreateHatchBrush")),
    (113, r"hatch type \d+ fore [0-9a-f]{8} back [0-9a-f]{8}",
     (144, "GetBrushType"), (145, "GetHatchForegroundColor"), (146, "GetHatchBackgroundColor")),
    (114, r"hatch argb:(?: [0-9a-f]{8}){8}", (156, "BitmapGetPixel")),
    (133, r"line same points \d+", (178, "CreateLineBrush")),
    (166, r"rect mode 4: \d+", (190, "CreateLineBrushFromRect")),
    (167, rf"angle 0 0 0: 0 rect(?: {F}){{4}}", (195, "CreateLineBrushFromRectWithAngle"), (92, "GetLineRect")),
    *((327 + 3*i, rf"wrap {i} got \d+", (206, "GetLineWrapMode")) for i in range(4)),
    (339, r"line wrap clamp \d+", (213, "CreateLineBrush")),
    (368, rf"linear blend 3:(?: {F}/{F}){{3}}", (248, "GetLineBlendCount"), (250, "GetLineBlend")),
    (369, r"texture fill \d+", (105, "FillRectangleI")),
    (377, r"pathgrad 1: \d+", (282, "CreatePathGradient")),
    (378, r"pathgrad 2: \d+", (282, "CreatePathGradient")),
    (379, "pathgrad 3" + PATH, (282, "CreatePathGradient"), *GETTERS),
    (380, "pathgrad 4" + PATH, (282, "CreatePathGradient"), *GETTERS),
    (381, rf"ellipse points \d+ center {F} {F} rect(?: {F}){{4}}",
     (308, "GetPointCount"), (313, "GetPathGradientCenterPoint"), (314, "GetPathGradientRect")),
    (382, rf"rotate prepend: 0(?: {F}){{6}}", (77, "GetMatrixElements")),
    (389, rf"points(?: {F}){{4}}", (338, "TransformMatrixPoints")),
    (390, r"singular invertible [01] invert \d+", (342, "IsMatrixInvertible"), (343, "InvertMatrix")),
)


def bind(source, output):
    if [n for n, _ in output] != list(range(1, 392)):
        raise ValueError("incomplete gdipbrush output")
    lines = source.splitlines()
    rows = []
    for number, pattern, *sites in FIELDS:
        _, value = output[number - 1]
        if not re.fullmatch(pattern, value):
            raise ValueError(f"unexpected gdipbrush output at {number}")
        for line, suffix in sites:
            name = "Gdip" + suffix
            if not re.search(r"\b" + name + r"\(", lines[line - 1]):
                raise ValueError(f"missing {name} at {line}")
            rows.append((name, line, number, value))
    return rows
