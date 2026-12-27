"""Additional x86 DirectWrite identities from the font and layout probes."""

from hashlib import sha256


FONT_SOURCE = "6ee16f47244720d79d2d34bd25c1294d310c1134add2ebee632e6b0793d9c192"
LAYOUT_SOURCE = "52f286a1e07806362c57bd7bf475d3b822b8a5d376e52227468f589b0bca69f0"


def _review(source, output, source_digest, record_digest, sites):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != source_digest:
        raise ValueError("unreviewed DirectWrite calls")
    lines = []
    for n, text in output:
        if n != len(lines) + 1 or "\n" in text or "\r" in text:
            raise ValueError("invalid DirectWrite line")
        lines.append(text)
    if sha256("\n".join(lines).encode()).hexdigest() != record_digest:
        raise ValueError("unreviewed DirectWrite replies")
    calls = source.splitlines()
    rows = []
    for api, site, n, field in sites:
        if api + "(" not in calls[site - 1] or field not in lines[n - 1]:
            raise ValueError(f"unexpected evidence for {api}")
        rows.append((api, site, n, lines[n - 1]))
    return rows


def font(source, output):
    return _review(source, output,
        "bada863d42f8b9bcd976721a5dbacbd4ab0d4cb7ac71ba58ebcf201939a96275",
        "243f36b37d91392993955ec1b7ea3f22d9c90fd7629784e91d655998fdfb24d2",
        (
            ("IDWriteFactory_GetSystemFontCollection", 180, 1, "collection 00000000"),
            # The first line is unreachable if GetFontFamily returned nonzero.
            # The later call at 61 discards its HRESULT.
            ("IDWriteFontCollection_GetFontFamily", 187, 1, "factory 00000000"),
            ("IDWriteFontCollection_FindFamilyName", 57, 3, "00000000 exists 1"),
            ("IDWriteFontFamily_GetFirstMatchingFont", 67, 5, "match 00000000"),
            ("IDWriteFont_IsSymbolFont", 69, 5, "symbol 0"),
            # Each BOOL starts at 7. Record presence and absence, not an HRESULT.
            ("IDWriteFont_HasCharacter", 75, 7, "has 41:1 3042:1 6f22:1 ff21:1 2460:1 1f600:0"),
            # The short-buffer call at 106 has its own error on this line.
            ("IDWriteLocalFontFileLoader_GetFilePathFromKey", 101, 10, "path 00000000"),
            ("IDWriteFontCollection_GetFontFromFontFace", 116, 12, "from face 00000000"),
            ("IDWriteFactory_CreateNumberSubstitution", 153, 44, "number substitution 00000000 1"),
        ))


def layout(source, output):
    return _review(source, output,
        "99d28ae9d2c4953447332acf2466660db9686e06ca473c2c51e7e527aab0e3e0",
        "332b22218cee21110cf924a2e4738c75d24a05b62069a3671bac757442435683",
        (
            ("IDWriteTextLayout_Draw", 81, 12, "plain Draw 0 runs 1"),
            ("IDWriteTextLayout1_SetCharacterSpacing", 107, 64, "SetCharacterSpacing 0 grows 9"),
            ("IDWriteFontFace_GetGlyphRunOutline", 148, 72, "GetGlyphRunOutline 0"),
        ))
