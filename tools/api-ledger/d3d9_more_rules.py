"""Additional reviewed Direct3D 9 result bindings."""

RULES = {
    "d3d9draw": [
        # The x86 draw guard emits this only after GetTexture returned a bound texture;
        # cases with null stages skip the address check entirely.
        ("d9draw", r"draw x86 address", "IDirect3DDevice9_GetTexture"),
    ],
}
