"""Direct3D 10 bindings from fully completed pre-crash cases.

The ledger's EXPECTED_CRASHES policy excludes each suite's measured crashing
tail case before these rules can contribute evidence.
"""

# Bind only commands whose own result prints the returned device, format support,
# resource description, or view description. State changes and draw calls are
# intentionally omitted: their pixel readbacks are not represented by a
# sufficiently specific output label in the shared binding contract.
RULES = {
    "d3d10res": [
        # fmt-10 / fmt-9_1 print real per-format results after device creation.
        ("device10", "fmt 1", "D3D10CreateDevice"),
        ("device10_1", "fmt 2", "D3D10CreateDevice1"),
        (
            "fmt 1",
            "fmt 1",
            "ID3D10Device_CheckFormatSupport ID3D10Device_CheckMultisampleQualityLevels",
        ),
        # These bind the first successful descriptor in tex-format-1, seq-29,
        # data3d-28, and buf-vb-size respectively.
        (
            "tex 0 2 8 8 1 1 1 0 0 0 0 1 0",
            "tex =",
            "ID3D10Device_CreateTexture2D ID3D10Texture2D_GetDesc",
        ),
        (
            "tex 0 1 4 1 1 1 0x1c",
            "tex =",
            "ID3D10Device_CreateTexture1D ID3D10Texture1D_GetDesc",
        ),
        (
            "tex 0 3 4 4 4 0 0x1c",
            "tex =",
            "ID3D10Device_CreateTexture3D ID3D10Texture3D_GetDesc",
        ),
        (
            "buf 0 1 0 1 0 0 0",
            "buf =",
            "ID3D10Device_CreateBuffer ID3D10Buffer_GetDesc",
        ),
        # Valid explicit RTV and DSV descriptions in view-t2-rtv / view-d2-dsv.
        (
            "rtv 6 0 0 4 1 0x10 0xffffffff 0x11",
            "rtv =",
            "ID3D10Device_CreateRenderTargetView ID3D10RenderTargetView_GetDesc",
        ),
        (
            "dsv 5 0 0 5 1 3 0 8",
            "dsv =",
            "ID3D10Device_CreateDepthStencilView ID3D10DepthStencilView_GetDesc",
        ),
    ],
    "d3d10draw": [
        # Every tri case prints the created render-target and texture descriptors.
        ("tex 0 2 16 16 1 1 28", "tex =", "ID3D10Device_CreateTexture2D ID3D10Texture2D_GetDesc"),
        (
            "rtv 0 0 nodesc",
            "rtv =",
            "ID3D10Device_CreateRenderTargetView ID3D10RenderTargetView_GetDesc",
        ),
    ],
}


def initial_bytes(seed, size):
    """The input stream used by fillinit in runner/d3dres.c."""
    data = bytearray()
    x = seed
    for _ in range(size):
        x ^= (x << 13) & 0xffffffff
        x ^= x >> 17
        x ^= (x << 5) & 0xffffffff
        data.append(x & 255)
    return data


def readbacks(case, lines, output):
    """Only attest a Map when every returned row matches the initialized input."""
    if case == "data-buffer":
        return buffer_transfers(lines, output)
    if case == "data-28":
        dimension, seed, width, depth, pitch = 2, 28, 32, 1, 0
        create = "tex 0 2 8 4 2 0 0x1c 0 8 0 0 1 0 init 28 32 0"
        desc = "tex = 8 4 4 2 1c 1 0 0 8 0 0"
    elif case == "data3d-28":
        dimension, seed, width, depth, pitch = 3, 78, 16, 4, 80
        create = "tex 0 3 4 4 4 0 0x1c 0 8 0 0 1 0 init 78 16 80"
        desc = "tex = 4 4 4 3 1c 0 8 0 0"
    else:
        return []
    if [s for _, s in lines[:3]] != ["device10", create, f"read 0 0 {width} 4 {depth}"]:
        return []
    data = initial_bytes(seed, (depth - 1) * pitch + 4 * width)
    expected = ["device10 ok", desc, f"read 4 {depth}"]
    for z in range(depth):
        for y in range(4):
            start = pitch * z + y * width
            expected.append(data[start:start + width].hex())
    if [s for _, s in output[:len(expected)]] != expected:
        return []
    return [(f"ID3D10Texture{dimension}D_Map", lines[2][0], *output[3])]


def buffer_transfers(lines, output):
    commands = [
        "device10", "buf 0 64 0 8 0 0 0 init 9", "read 0 0 64 1 1",
        "update 0 0 10 0 0 4 0 0 20 1 1", "read 0 0 64 1 1",
        "update 0 0 11 0 0", "read 0 0 64 1 1", "buf 1 64 0 8 0 0 0",
        "copysub 1 0 8 0 0 0 0 0 0 0 16 1 1", "read 1 0 64 1 1",
        "copy 1 0", "read 1 0 64 1 1",
    ]
    if [s for _, s in lines] != commands:
        return []
    desc = "buf = 40 0 8 0 0"
    read = "read 1 1"
    before = initial_bytes(9, 64)
    partial = before[:4] + initial_bytes(10, 16) + before[20:]
    full = initial_bytes(11, 64)
    expected = ["device10 ok", desc, read, before.hex(), read, partial.hex(),
                read, full.hex(), desc, read, None, read, full.hex()]
    if len(output) != len(expected) or any(s != v for (_, s), v in zip(output, expected) if v is not None):
        return []
    # Only the 16 bytes at offset 8 were copied into the uninitialized buffer.
    region = output[10][1]
    if len(region) != 128 or any(c not in "0123456789abcdef" for c in region):
        return []
    if region[16:48] != full[:16].hex() or region == full.hex():
        return []
    rows = [("ID3D10Buffer_Map", lines[i][0], *output[j]) for i, j in ((2, 3), (4, 5), (6, 7), (11, 12))]
    for method, i, j in (("UpdateSubresource", 3, 5), ("UpdateSubresource", 5, 7),
                         ("CopySubresourceRegion", 8, 10), ("CopyResource", 10, 12)):
        rows.append(("ID3D10Device_" + method, lines[i][0], *output[j]))
    return rows
