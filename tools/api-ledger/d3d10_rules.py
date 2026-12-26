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
