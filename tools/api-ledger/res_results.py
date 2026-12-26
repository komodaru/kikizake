"""Successful observations from the x86 executable resource probe."""

from hashlib import sha256


SOURCE = "a41de2670708ccfa6d4dc9fd589d6da1f25424082ad78f6f4efbe0b07a3d557a"
RECORD_SOURCE = "f3b13391c35e6478e3a3fb591757d2f1b32879a010b21f95b63875557d800d9a"


def expression(expr, error):
    """E prints the stringified C expression with a minimum width of 70."""
    return f"{expr:<70} = 1 err {error}"


# Positions distinguish repeated helper invocations. The callback lines show
# enumeration reaching the callback, without claiming a BOOL return value.
REPLIES = (
    (1, "type MYTYPE", ("EnumResourceTypesA", 85)),
    (2, "  name LOWER langs 0409", ("EnumResourceNamesA", 29), ("EnumResourceLanguagesA", 22)),
    # Only the ffff arm calls FindResourceA. A positive size and the bytes
    # read through LockResource require the guarded load to have run.
    (24, "find #201 #10 lang ffff: 1 err 0 size 6 bytes 010002000300",
     ("FindResourceA", 37), ("SizeofResource", 41), ("LoadResource", 42), ("LockResource", 44)),
    (35, "find #200 #10 lang 409: 1 err 0 size 17 bytes 7263646174612062797465730034127856",
     ("FindResourceExA", 37)),
    (44, "LoadStringA 1 cap 64: 5 err 57005 [68656c6c6f00] next 23", ("LoadStringA", 53)),
    (57, "LoadStringW 1 cap 64: 5 err 57005 [00680065006c006c006f0000]", ("LoadStringW", 62)),
    (60, "LoadStringW 1 cap 0: 5 err 57005 [00680065006c006c006f after 0007]", ("LoadStringW", 62)),
    (72, "menu 1 count 2", ("LoadMenuA", 117), ("GetMenuItemCount", 118)),
    (74, "  item 1: 1 id 403 type 0 state 8 sub 0 text [&Help] cch 5", ("GetMenuItemInfoA", 80)),
    # All four queries on line 121 use the submenu returned on line 120.
    (76, "sub count 3 id0 401 id1 0 state2 1", ("GetSubMenu", 120), ("GetMenuItemCount", 121),
     ("GetMenuItemID", 121), ("GetMenuState", 121)),
    (80, "GetMenuStringA 5 [&Help]", ("GetMenuStringA", 124)),
    (82, "CheckMenuItem 0 0", ("CheckMenuItem", 126)),
    # Only command 402 succeeded. The second result is for missing ID 999.
    (83, "EnableMenuItem 1 -1", ("EnableMenuItem", 127)),
    (84, expression("DestroyMenu(m)", 57005), ("DestroyMenu", 128)),
    (86, "accel 1 count 2 [9 4f 401] [1 70 403] count only 2",
     ("LoadAcceleratorsA", 131), ("CopyAcceleratorTableA", 133), ("CopyAcceleratorTableA", 136)),
    (89, expression("GetFileVersionInfoA(path, 0, vs, vi)", 0), ("GetFileVersionInfoA", 149)),
    (90, expression(r'VerQueryValueA(vi, "\\", (void **)&ff, &len)', 0), ("VerQueryValueA", 152)),
    (92, expression(r'VerQueryValueA(vi, "\\VarFileInfo\\Translation", (void **)&tr, &len)', 0),
     ("VerQueryValueA", 155)),
    (99, expression(r'VerQueryValueW(vi, L"\\StringFileInfo\\041104b0\\FileDescription", (void **)&wv, &len)', 0),
     ("VerQueryValueW", 168)),
)


def bind(source, output):
    # Pin control flow as well as the sites. A declaration, disabled branch
    # or changed helper could otherwise leave the same API spelling in place.
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != SOURCE:
        raise ValueError("unexpected res.c revision")
    if [ln for ln, _ in output] != list(range(1, 102)):
        raise ValueError("incomplete or reordered resource transcript")
    lines = source.splitlines()
    rows = []
    for number, expected, *sites in REPLIES:
        ln, reply = output[number - 1]
        if reply != expected or sum(text == expected for _, text in output) != 1:
            raise ValueError(f"unexpected or ambiguous resource result at line {number}")
        for name, line in sites:
            if name + "(" not in lines[line - 1]:
                raise ValueError(f"missing {name} at res.c:{line}")
            rows.append((name, line, ln, reply))
    return rows
