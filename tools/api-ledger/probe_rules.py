"""Bindings backed by the pinned golden/probes Windows recordings."""

# Whole-interface sweeps whose output lines have the form "api <symbol> <hresult>".
# They need no per-line rules: the symbol in the line is the API the neighbouring
# measurement macro invokes, and windows.py validates both sides against the source.
MARKER_PROBES = ("ddapisweep",)

H = r"(?:0x)?[0-9a-f]+"

RULES = {
    "dxgienum": [
        (r"  EnumAdapters same [01]", "IDXGIFactory1_EnumAdapters"),
    ],
    "ddraw": [
        (rf"GetCaps {H} hel blt [01] colorkey [01] stretch [01]", "IDirectDraw7_GetCaps"),
        (rf"GetAvailableVidMem agp texture {H} total (?:nonzero|0) free (?:nonzero|0)", "IDirectDraw7_GetAvailableVidMem"),
        (rf"GetDisplayMode {H} bpp \d+", "IDirectDraw7_GetDisplayMode"),
        (r"default format flags .*", "IDirectDrawSurface7_GetPixelFormat"),
    ],
    "ddmode": [
        (rf"GetDisplayMode {H} \d+x\d+", "IDirectDraw_GetDisplayMode"),
        (rf"RestoreDisplayMode {H}", "IDirectDraw_RestoreDisplayMode"),
        (rf"again 640x480 {H}: .*", "IDirectDraw_SetDisplayMode"),
    ],
    "ddrefs": [
        (rf"GetDDInterface {H}", "IDirectDrawSurface7_GetDDInterface"),
        (rf"GetGDISurface {H}", "IDirectDraw7_GetGDISurface"),
    ],
    "ddvblank": [
        (rf"BLOCK(?:BEGIN|END|BEGINEVENT) {H}", "IDirectDraw_WaitForVerticalBlank"),
        (rf"GetVerticalBlankStatus {H} bool [01]", "IDirectDraw_GetVerticalBlankStatus"),
    ],
    "d3d7state": [
        (r"surfaces with a render target [1-9]\d*", "IDirectDraw7_EnumSurfaces"),
    ],
    "outptr2": [
        (rf"DirectDrawCreateClipper: ret {H} half [01] null [01]", "DirectDrawCreateClipper"),
    ],
}
