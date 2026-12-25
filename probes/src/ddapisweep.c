/* DirectDraw's versioned COM API surface, invoked once method by method on real objects.
 * Inert and invalid arguments are deliberate where an operation does not apply to a small
 * system-memory surface; the printed error is still Windows' answer to the call.
 * libs: -lddraw -ldxguid */
#define COBJMACROS
#include "../probe.h"
#include <ddraw.h>

/* GetScanLine legitimately answers DDERR_VERTICALBLANKINPROGRESS when the beam is in
 * the blanking interval. That answer is timing noise here, not a property of the call,
 * so retry it (and any other call reporting that transient state) briefly. */
#define MEASURE(symbol, call) do { \
    HRESULT hr_; \
    int spin_ = 1000; \
    do { hr_ = (call); } while (hr_ == DDERR_VERTICALBLANKINPROGRESS && --spin_ > 0); \
    printf("api " #symbol " %08lx\n", (unsigned long)hr_); \
} while (0)

/* The video-port interfaces are absent from the mingw headers. Their ABI is the same
 * COM vtable ABI as the typed interfaces above; the slot numbers are the pinned Windows
 * interface layout. The macros keep the measured API names explicit at each call site. */
typedef HRESULT (WINAPI *DDVP_FN2)(void *, UINT_PTR, UINT_PTR);
typedef HRESULT (WINAPI *DDVP_FN3)(void *, UINT_PTR, UINT_PTR, UINT_PTR);
typedef HRESULT (WINAPI *DDVP_FN4)(void *, UINT_PTR, UINT_PTR, UINT_PTR, UINT_PTR);
#define DDVP_CALL2(p, slot, a, b) ((DDVP_FN2)(*(void ***)(p))[slot])((p), (UINT_PTR)(a), (UINT_PTR)(b))
#define DDVP_CALL3(p, slot, a, b, c) ((DDVP_FN3)(*(void ***)(p))[slot])((p), (UINT_PTR)(a), (UINT_PTR)(b), (UINT_PTR)(c))
#define DDVP_CALL4(p, slot, a, b, c, d) ((DDVP_FN4)(*(void ***)(p))[slot])((p), (UINT_PTR)(a), (UINT_PTR)(b), (UINT_PTR)(c), (UINT_PTR)(d))
#define IDDVideoPortContainer_CreateVideoPort(p, a, b, c, d) DDVP_CALL4(p, 3, a, b, c, d)
#define IDDVideoPortContainer_EnumVideoPorts(p, a, b, c, d) DDVP_CALL4(p, 4, a, b, c, d)
#define IDDVideoPortContainer_GetVideoPortConnectInfo(p, a, b, c) DDVP_CALL3(p, 5, a, b, c)
#define IDDVideoPortContainer_QueryVideoPortStatus(p, a, b) DDVP_CALL2(p, 6, a, b)

typedef struct DDVideoPortConnectSweep {
    DWORD size;
    DWORD port_width;
    GUID type_id;
    DWORD flags;
    ULONG_PTR reserved1;
} DDVideoPortConnectSweep;

typedef struct DDVideoPortDescSweep {
    DWORD size;
    DWORD field_width;
    DWORD vbi_width;
    DWORD field_height;
    DWORD microseconds_per_field;
    DWORD max_pixels_per_second;
    DWORD video_port_id;
    DWORD reserved1;
    DDVideoPortConnectSweep connect;
    ULONG_PTR reserved2;
    ULONG_PTR reserved3;
} DDVideoPortDescSweep;

typedef struct DDVideoPortStatusSweep {
    DWORD size;
    DWORD in_use;
    DWORD flags;
    DWORD reserved1;
    DDVideoPortConnectSweep connect;
    ULONG_PTR reserved2;
    ULONG_PTR reserved3;
} DDVideoPortStatusSweep;

static const GUID IID_DDVIDEOPORTCONTAINER_SWEEP =
    { 0x6c142760, 0xa733, 0x11ce, { 0xa5, 0x21, 0x00, 0x20, 0xaf, 0x0b, 0xe5, 0x60 } };

static BOOL CALLBACK device_cb_a(GUID *guid, char *description, char *name, void *context) {
    (void)guid; (void)description; (void)name; (void)context;
    return DDENUMRET_CANCEL;
}
static BOOL CALLBACK device_cb_w(GUID *guid, wchar_t *description, wchar_t *name, void *context) {
    (void)guid; (void)description; (void)name; (void)context;
    return DDENUMRET_CANCEL;
}
static BOOL CALLBACK device_ex_cb_a(GUID *guid, char *description, char *name, void *context, HMONITOR monitor) {
    (void)guid; (void)description; (void)name; (void)context; (void)monitor;
    return DDENUMRET_CANCEL;
}
static BOOL CALLBACK device_ex_cb_w(GUID *guid, wchar_t *description, wchar_t *name, void *context, HMONITOR monitor) {
    (void)guid; (void)description; (void)name; (void)context; (void)monitor;
    return DDENUMRET_CANCEL;
}
static HRESULT CALLBACK mode_cb1(DDSURFACEDESC *desc, void *context) {
    (void)desc; (void)context; return DDENUMRET_CANCEL;
}
static HRESULT CALLBACK mode_cb2(DDSURFACEDESC2 *desc, void *context) {
    (void)desc; (void)context; return DDENUMRET_CANCEL;
}
static HRESULT CALLBACK surface_cb1(IDirectDrawSurface *surface, DDSURFACEDESC *desc, void *context) {
    (void)desc; (void)context; if (surface) IDirectDrawSurface_Release(surface); return DDENUMRET_CANCEL;
}
static HRESULT CALLBACK surface_cb4(IDirectDrawSurface4 *surface, DDSURFACEDESC2 *desc, void *context) {
    (void)desc; (void)context; if (surface) IDirectDrawSurface4_Release(surface); return DDENUMRET_CANCEL;
}
static HRESULT CALLBACK surface_cb7(IDirectDrawSurface7 *surface, DDSURFACEDESC2 *desc, void *context) {
    (void)desc; (void)context; if (surface) IDirectDrawSurface7_Release(surface); return DDENUMRET_CANCEL;
}

static void rgb_format(DDPIXELFORMAT *format, int alpha) {
    memset(format, 0, sizeof *format);
    format->dwSize = sizeof *format;
    format->dwFlags = DDPF_RGB | (alpha ? DDPF_ALPHAPIXELS : 0);
    format->dwRGBBitCount = 32;
    format->dwRBitMask = 0xff0000;
    format->dwGBitMask = 0xff00;
    format->dwBBitMask = 0xff;
    if (alpha) format->dwRGBAlphaBitMask = 0xff000000;
}
static void init_desc1(DDSURFACEDESC *desc) {
    memset(desc, 0, sizeof *desc);
    desc->dwSize = sizeof *desc;
    desc->dwFlags = DDSD_CAPS | DDSD_WIDTH | DDSD_HEIGHT | DDSD_PIXELFORMAT;
    desc->dwWidth = 4; desc->dwHeight = 4;
    desc->ddsCaps.dwCaps = DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY;
    rgb_format(&desc->ddpfPixelFormat, 0);
}
static void init_desc2(DDSURFACEDESC2 *desc) {
    memset(desc, 0, sizeof *desc);
    desc->dwSize = sizeof *desc;
    desc->dwFlags = DDSD_CAPS | DDSD_WIDTH | DDSD_HEIGHT | DDSD_PIXELFORMAT;
    desc->dwWidth = 4; desc->dwHeight = 4;
    desc->ddsCaps.dwCaps = DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY;
    rgb_format(&desc->ddpfPixelFormat, 0);
}
static IDirectDrawSurface7 *make_surface7(IDirectDraw7 *dd, DWORD caps, int alpha) {
    DDSURFACEDESC2 desc;
    init_desc2(&desc);
    desc.ddsCaps.dwCaps = caps;
    rgb_format(&desc.ddpfPixelFormat, alpha);
    IDirectDrawSurface7 *surface = NULL;
    IDirectDraw7_CreateSurface(dd, &desc, &surface, NULL);
    return surface;
}


static void object_IDirectDraw(IDirectDraw *dd) {
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    IDirectDrawSurface *surface = NULL, *duplicate = NULL, *gdi = NULL;
    PALETTEENTRY entries[256] = { 0 };
    DDSURFACEDESC desc, mode;
    init_desc1(&desc);
    memset(&mode, 0, sizeof mode); mode.dwSize = sizeof mode;
    DDCAPS hal, hel;
    memset(&hal, 0, sizeof hal); memset(&hel, 0, sizeof hel);
    hal.dwSize = sizeof hal; hel.dwSize = sizeof hel;
    DWORD count = 16, codes[16] = { 0 }, frequency = 0, scanline = 0;
    WINBOOL vblank = 0;

    MEASURE(IDirectDraw_SetCooperativeLevel, IDirectDraw_SetCooperativeLevel(dd, GetDesktopWindow(), DDSCL_NORMAL));
    MEASURE(IDirectDraw_Compact, IDirectDraw_Compact(dd));
    MEASURE(IDirectDraw_CreateClipper, IDirectDraw_CreateClipper(dd, 0, &clipper, NULL));
    MEASURE(IDirectDraw_CreatePalette, IDirectDraw_CreatePalette(dd, DDPCAPS_8BIT | DDPCAPS_ALLOW256, entries, &palette, NULL));
    MEASURE(IDirectDraw_CreateSurface, IDirectDraw_CreateSurface(dd, &desc, &surface, NULL));
    if (surface) {
    MEASURE(IDirectDraw_DuplicateSurface, IDirectDraw_DuplicateSurface(dd, surface, &duplicate));
    }
    MEASURE(IDirectDraw_EnumDisplayModes, IDirectDraw_EnumDisplayModes(dd, 0, NULL, NULL, mode_cb1));
    MEASURE(IDirectDraw_EnumSurfaces, IDirectDraw_EnumSurfaces(dd, DDENUMSURFACES_ALL | DDENUMSURFACES_DOESEXIST, NULL, NULL, surface_cb1));
    MEASURE(IDirectDraw_FlipToGDISurface, IDirectDraw_FlipToGDISurface(dd));
    MEASURE(IDirectDraw_GetCaps, IDirectDraw_GetCaps(dd, &hal, &hel));
    MEASURE(IDirectDraw_GetDisplayMode, IDirectDraw_GetDisplayMode(dd, &mode));
    MEASURE(IDirectDraw_GetFourCCCodes, IDirectDraw_GetFourCCCodes(dd, &count, codes));
    MEASURE(IDirectDraw_GetGDISurface, IDirectDraw_GetGDISurface(dd, &gdi));
    MEASURE(IDirectDraw_GetMonitorFrequency, IDirectDraw_GetMonitorFrequency(dd, &frequency));
    MEASURE(IDirectDraw_GetScanLine, IDirectDraw_GetScanLine(dd, &scanline));
    MEASURE(IDirectDraw_GetVerticalBlankStatus, IDirectDraw_GetVerticalBlankStatus(dd, &vblank));
    MEASURE(IDirectDraw_Initialize, IDirectDraw_Initialize(dd, NULL));
    MEASURE(IDirectDraw_RestoreDisplayMode, IDirectDraw_RestoreDisplayMode(dd));
    MEASURE(IDirectDraw_SetDisplayMode, IDirectDraw_SetDisplayMode(dd, 0, 0, 0));
    MEASURE(IDirectDraw_WaitForVerticalBlank, IDirectDraw_WaitForVerticalBlank(dd, DDWAITVB_BLOCKBEGIN, NULL));

    if (gdi) IDirectDrawSurface_Release(gdi);
    if (duplicate) IDirectDrawSurface_Release(duplicate);
    if (surface) IDirectDrawSurface_Release(surface);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void object_IDirectDraw2(IDirectDraw2 *dd) {
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    IDirectDrawSurface *surface = NULL, *duplicate = NULL, *gdi = NULL;
    PALETTEENTRY entries[256] = { 0 };
    DDSURFACEDESC desc, mode;
    init_desc1(&desc);
    memset(&mode, 0, sizeof mode); mode.dwSize = sizeof mode;
    DDCAPS hal, hel;
    memset(&hal, 0, sizeof hal); memset(&hel, 0, sizeof hel);
    hal.dwSize = sizeof hal; hel.dwSize = sizeof hel;
    DWORD count = 16, codes[16] = { 0 }, frequency = 0, scanline = 0;
    WINBOOL vblank = 0;

    MEASURE(IDirectDraw2_SetCooperativeLevel, IDirectDraw2_SetCooperativeLevel(dd, GetDesktopWindow(), DDSCL_NORMAL));
    MEASURE(IDirectDraw2_Compact, IDirectDraw2_Compact(dd));
    MEASURE(IDirectDraw2_CreateClipper, IDirectDraw2_CreateClipper(dd, 0, &clipper, NULL));
    MEASURE(IDirectDraw2_CreatePalette, IDirectDraw2_CreatePalette(dd, DDPCAPS_8BIT | DDPCAPS_ALLOW256, entries, &palette, NULL));
    MEASURE(IDirectDraw2_CreateSurface, IDirectDraw2_CreateSurface(dd, &desc, &surface, NULL));
    if (surface) {
    MEASURE(IDirectDraw2_DuplicateSurface, IDirectDraw2_DuplicateSurface(dd, surface, &duplicate));
    }
    MEASURE(IDirectDraw2_EnumDisplayModes, IDirectDraw2_EnumDisplayModes(dd, 0, NULL, NULL, mode_cb1));
    MEASURE(IDirectDraw2_EnumSurfaces, IDirectDraw2_EnumSurfaces(dd, DDENUMSURFACES_ALL | DDENUMSURFACES_DOESEXIST, NULL, NULL, surface_cb1));
    MEASURE(IDirectDraw2_FlipToGDISurface, IDirectDraw2_FlipToGDISurface(dd));
    MEASURE(IDirectDraw2_GetCaps, IDirectDraw2_GetCaps(dd, &hal, &hel));
    MEASURE(IDirectDraw2_GetDisplayMode, IDirectDraw2_GetDisplayMode(dd, &mode));
    MEASURE(IDirectDraw2_GetFourCCCodes, IDirectDraw2_GetFourCCCodes(dd, &count, codes));
    MEASURE(IDirectDraw2_GetGDISurface, IDirectDraw2_GetGDISurface(dd, &gdi));
    MEASURE(IDirectDraw2_GetMonitorFrequency, IDirectDraw2_GetMonitorFrequency(dd, &frequency));
    MEASURE(IDirectDraw2_GetScanLine, IDirectDraw2_GetScanLine(dd, &scanline));
    MEASURE(IDirectDraw2_GetVerticalBlankStatus, IDirectDraw2_GetVerticalBlankStatus(dd, &vblank));
    MEASURE(IDirectDraw2_Initialize, IDirectDraw2_Initialize(dd, NULL));
    MEASURE(IDirectDraw2_RestoreDisplayMode, IDirectDraw2_RestoreDisplayMode(dd));
    MEASURE(IDirectDraw2_SetDisplayMode, IDirectDraw2_SetDisplayMode(dd, 0, 0, 0, 0, 0));
    MEASURE(IDirectDraw2_WaitForVerticalBlank, IDirectDraw2_WaitForVerticalBlank(dd, DDWAITVB_BLOCKBEGIN, NULL));
    DDSCAPS memory_caps;
    memset(&memory_caps, 0, sizeof memory_caps);
    DWORD total = 0, free_mem = 0;
    MEASURE(IDirectDraw2_GetAvailableVidMem, IDirectDraw2_GetAvailableVidMem(dd, &memory_caps, &total, &free_mem));

    if (gdi) IDirectDrawSurface_Release(gdi);
    if (duplicate) IDirectDrawSurface_Release(duplicate);
    if (surface) IDirectDrawSurface_Release(surface);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void object_IDirectDraw4(IDirectDraw4 *dd) {
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    IDirectDrawSurface4 *surface = NULL, *duplicate = NULL, *gdi = NULL;
    PALETTEENTRY entries[256] = { 0 };
    DDSURFACEDESC2 desc, mode;
    init_desc2(&desc);
    memset(&mode, 0, sizeof mode); mode.dwSize = sizeof mode;
    DDCAPS hal, hel;
    memset(&hal, 0, sizeof hal); memset(&hel, 0, sizeof hel);
    hal.dwSize = sizeof hal; hel.dwSize = sizeof hel;
    DWORD count = 16, codes[16] = { 0 }, frequency = 0, scanline = 0;
    WINBOOL vblank = 0;

    MEASURE(IDirectDraw4_SetCooperativeLevel, IDirectDraw4_SetCooperativeLevel(dd, GetDesktopWindow(), DDSCL_NORMAL));
    MEASURE(IDirectDraw4_Compact, IDirectDraw4_Compact(dd));
    MEASURE(IDirectDraw4_CreateClipper, IDirectDraw4_CreateClipper(dd, 0, &clipper, NULL));
    MEASURE(IDirectDraw4_CreatePalette, IDirectDraw4_CreatePalette(dd, DDPCAPS_8BIT | DDPCAPS_ALLOW256, entries, &palette, NULL));
    MEASURE(IDirectDraw4_CreateSurface, IDirectDraw4_CreateSurface(dd, &desc, &surface, NULL));
    if (surface) {
    MEASURE(IDirectDraw4_DuplicateSurface, IDirectDraw4_DuplicateSurface(dd, surface, &duplicate));
    }
    MEASURE(IDirectDraw4_EnumDisplayModes, IDirectDraw4_EnumDisplayModes(dd, 0, NULL, NULL, mode_cb2));
    MEASURE(IDirectDraw4_EnumSurfaces, IDirectDraw4_EnumSurfaces(dd, DDENUMSURFACES_ALL | DDENUMSURFACES_DOESEXIST, NULL, NULL, surface_cb4));
    MEASURE(IDirectDraw4_FlipToGDISurface, IDirectDraw4_FlipToGDISurface(dd));
    MEASURE(IDirectDraw4_GetCaps, IDirectDraw4_GetCaps(dd, &hal, &hel));
    MEASURE(IDirectDraw4_GetDisplayMode, IDirectDraw4_GetDisplayMode(dd, &mode));
    MEASURE(IDirectDraw4_GetFourCCCodes, IDirectDraw4_GetFourCCCodes(dd, &count, codes));
    MEASURE(IDirectDraw4_GetGDISurface, IDirectDraw4_GetGDISurface(dd, &gdi));
    MEASURE(IDirectDraw4_GetMonitorFrequency, IDirectDraw4_GetMonitorFrequency(dd, &frequency));
    MEASURE(IDirectDraw4_GetScanLine, IDirectDraw4_GetScanLine(dd, &scanline));
    MEASURE(IDirectDraw4_GetVerticalBlankStatus, IDirectDraw4_GetVerticalBlankStatus(dd, &vblank));
    MEASURE(IDirectDraw4_Initialize, IDirectDraw4_Initialize(dd, NULL));
    MEASURE(IDirectDraw4_RestoreDisplayMode, IDirectDraw4_RestoreDisplayMode(dd));
    MEASURE(IDirectDraw4_SetDisplayMode, IDirectDraw4_SetDisplayMode(dd, 0, 0, 0, 0, 0));
    MEASURE(IDirectDraw4_WaitForVerticalBlank, IDirectDraw4_WaitForVerticalBlank(dd, DDWAITVB_BLOCKBEGIN, NULL));
    DDSCAPS2 memory_caps;
    memset(&memory_caps, 0, sizeof memory_caps);
    DWORD total = 0, free_mem = 0;
    MEASURE(IDirectDraw4_GetAvailableVidMem, IDirectDraw4_GetAvailableVidMem(dd, &memory_caps, &total, &free_mem));
    IDirectDrawSurface4 *surface_dc = NULL;
    HDC surface_hdc = NULL;
    if (surface && IDirectDrawSurface4_GetDC(surface, &surface_hdc) == DD_OK) {
        MEASURE(IDirectDraw4_GetSurfaceFromDC, IDirectDraw4_GetSurfaceFromDC(dd, surface_hdc, &surface_dc));
        IDirectDrawSurface4_ReleaseDC(surface, surface_hdc);
    } else {
        MEASURE(IDirectDraw4_GetSurfaceFromDC, IDirectDraw4_GetSurfaceFromDC(dd, NULL, &surface_dc));
    }
    MEASURE(IDirectDraw4_RestoreAllSurfaces, IDirectDraw4_RestoreAllSurfaces(dd));
    MEASURE(IDirectDraw4_TestCooperativeLevel, IDirectDraw4_TestCooperativeLevel(dd));
    DDDEVICEIDENTIFIER identifier;
    memset(&identifier, 0, sizeof identifier);
    MEASURE(IDirectDraw4_GetDeviceIdentifier, IDirectDraw4_GetDeviceIdentifier(dd, &identifier, 0));

    if (surface_dc) IDirectDrawSurface4_Release(surface_dc);
    if (gdi) IDirectDrawSurface4_Release(gdi);
    if (duplicate) IDirectDrawSurface4_Release(duplicate);
    if (surface) IDirectDrawSurface4_Release(surface);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void object_IDirectDraw7(IDirectDraw7 *dd) {
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    IDirectDrawSurface7 *surface = NULL, *duplicate = NULL, *gdi = NULL;
    PALETTEENTRY entries[256] = { 0 };
    DDSURFACEDESC2 desc, mode;
    init_desc2(&desc);
    memset(&mode, 0, sizeof mode); mode.dwSize = sizeof mode;
    DDCAPS hal, hel;
    memset(&hal, 0, sizeof hal); memset(&hel, 0, sizeof hel);
    hal.dwSize = sizeof hal; hel.dwSize = sizeof hel;
    DWORD count = 16, codes[16] = { 0 }, frequency = 0, scanline = 0;
    WINBOOL vblank = 0;

    MEASURE(IDirectDraw7_SetCooperativeLevel, IDirectDraw7_SetCooperativeLevel(dd, GetDesktopWindow(), DDSCL_NORMAL));
    MEASURE(IDirectDraw7_Compact, IDirectDraw7_Compact(dd));
    MEASURE(IDirectDraw7_CreateClipper, IDirectDraw7_CreateClipper(dd, 0, &clipper, NULL));
    MEASURE(IDirectDraw7_CreatePalette, IDirectDraw7_CreatePalette(dd, DDPCAPS_8BIT | DDPCAPS_ALLOW256, entries, &palette, NULL));
    MEASURE(IDirectDraw7_CreateSurface, IDirectDraw7_CreateSurface(dd, &desc, &surface, NULL));
    if (surface) {
    MEASURE(IDirectDraw7_DuplicateSurface, IDirectDraw7_DuplicateSurface(dd, surface, &duplicate));
    }
    MEASURE(IDirectDraw7_EnumDisplayModes, IDirectDraw7_EnumDisplayModes(dd, 0, NULL, NULL, mode_cb2));
    MEASURE(IDirectDraw7_EnumSurfaces, IDirectDraw7_EnumSurfaces(dd, DDENUMSURFACES_ALL | DDENUMSURFACES_DOESEXIST, NULL, NULL, surface_cb7));
    MEASURE(IDirectDraw7_FlipToGDISurface, IDirectDraw7_FlipToGDISurface(dd));
    MEASURE(IDirectDraw7_GetCaps, IDirectDraw7_GetCaps(dd, &hal, &hel));
    MEASURE(IDirectDraw7_GetDisplayMode, IDirectDraw7_GetDisplayMode(dd, &mode));
    MEASURE(IDirectDraw7_GetFourCCCodes, IDirectDraw7_GetFourCCCodes(dd, &count, codes));
    MEASURE(IDirectDraw7_GetGDISurface, IDirectDraw7_GetGDISurface(dd, &gdi));
    MEASURE(IDirectDraw7_GetMonitorFrequency, IDirectDraw7_GetMonitorFrequency(dd, &frequency));
    MEASURE(IDirectDraw7_GetScanLine, IDirectDraw7_GetScanLine(dd, &scanline));
    MEASURE(IDirectDraw7_GetVerticalBlankStatus, IDirectDraw7_GetVerticalBlankStatus(dd, &vblank));
    MEASURE(IDirectDraw7_Initialize, IDirectDraw7_Initialize(dd, NULL));
    MEASURE(IDirectDraw7_RestoreDisplayMode, IDirectDraw7_RestoreDisplayMode(dd));
    MEASURE(IDirectDraw7_SetDisplayMode, IDirectDraw7_SetDisplayMode(dd, 0, 0, 0, 0, 0));
    MEASURE(IDirectDraw7_WaitForVerticalBlank, IDirectDraw7_WaitForVerticalBlank(dd, DDWAITVB_BLOCKBEGIN, NULL));
    DDSCAPS2 memory_caps;
    memset(&memory_caps, 0, sizeof memory_caps);
    DWORD total = 0, free_mem = 0;
    MEASURE(IDirectDraw7_GetAvailableVidMem, IDirectDraw7_GetAvailableVidMem(dd, &memory_caps, &total, &free_mem));
    IDirectDrawSurface7 *surface_dc = NULL;
    HDC surface_hdc = NULL;
    if (surface && IDirectDrawSurface7_GetDC(surface, &surface_hdc) == DD_OK) {
        MEASURE(IDirectDraw7_GetSurfaceFromDC, IDirectDraw7_GetSurfaceFromDC(dd, surface_hdc, &surface_dc));
        IDirectDrawSurface7_ReleaseDC(surface, surface_hdc);
    } else {
        MEASURE(IDirectDraw7_GetSurfaceFromDC, IDirectDraw7_GetSurfaceFromDC(dd, NULL, &surface_dc));
    }
    MEASURE(IDirectDraw7_RestoreAllSurfaces, IDirectDraw7_RestoreAllSurfaces(dd));
    MEASURE(IDirectDraw7_TestCooperativeLevel, IDirectDraw7_TestCooperativeLevel(dd));
    DDDEVICEIDENTIFIER2 identifier;
    memset(&identifier, 0, sizeof identifier);
    MEASURE(IDirectDraw7_GetDeviceIdentifier, IDirectDraw7_GetDeviceIdentifier(dd, &identifier, 0));
    DWORD mode_timeout = 0;
    MEASURE(IDirectDraw7_StartModeTest, IDirectDraw7_StartModeTest(dd, NULL, 0, 0));
    MEASURE(IDirectDraw7_EvaluateMode, IDirectDraw7_EvaluateMode(dd, 0, &mode_timeout));

    if (surface_dc) IDirectDrawSurface7_Release(surface_dc);
    if (gdi) IDirectDrawSurface7_Release(gdi);
    if (duplicate) IDirectDrawSurface7_Release(duplicate);
    if (surface) IDirectDrawSurface7_Release(surface);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void sweep_surface1(IDirectDraw7 *dd, IDirectDrawSurface *s) {
    RECT rect = { 0, 0, 1, 1 };
    DDCOLORKEY key = { 0, 0 };
    IDirectDrawSurface *attached = NULL;
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    HDC dc = NULL; LONG x = 0, y = 0;
    DDSCAPS caps; memset(&caps, 0, sizeof caps);
    DDSURFACEDESC desc, initial, locked, replacement;
    init_desc1(&desc); init_desc1(&initial); init_desc1(&locked); init_desc1(&replacement);
    replacement.dwSize = 0;
    DDPIXELFORMAT format; memset(&format, 0, sizeof format); format.dwSize = sizeof format;
    void *owner = NULL;

    MEASURE(IDirectDrawSurface_AddAttachedSurface, IDirectDrawSurface_AddAttachedSurface(s, s));
    MEASURE(IDirectDrawSurface_AddOverlayDirtyRect, IDirectDrawSurface_AddOverlayDirtyRect(s, &rect));
    MEASURE(IDirectDrawSurface_Blt, IDirectDrawSurface_Blt(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface_BltBatch, IDirectDrawSurface_BltBatch(s, NULL, 0, 0));
    MEASURE(IDirectDrawSurface_BltFast, IDirectDrawSurface_BltFast(s, 0, 0, s, &rect, 0));
    MEASURE(IDirectDrawSurface_DeleteAttachedSurface, IDirectDrawSurface_DeleteAttachedSurface(s, 0, s));
    MEASURE(IDirectDrawSurface_EnumAttachedSurfaces, IDirectDrawSurface_EnumAttachedSurfaces(s, NULL, surface_cb1));
    MEASURE(IDirectDrawSurface_EnumOverlayZOrders, IDirectDrawSurface_EnumOverlayZOrders(s, 0, NULL, surface_cb1));
    MEASURE(IDirectDrawSurface_Flip, IDirectDrawSurface_Flip(s, NULL, 0));
    MEASURE(IDirectDrawSurface_GetAttachedSurface, IDirectDrawSurface_GetAttachedSurface(s, &caps, &attached));
    MEASURE(IDirectDrawSurface_GetBltStatus, IDirectDrawSurface_GetBltStatus(s, DDGBS_ISBLTDONE));
    MEASURE(IDirectDrawSurface_GetCaps, IDirectDrawSurface_GetCaps(s, &caps));
    MEASURE(IDirectDrawSurface_GetClipper, IDirectDrawSurface_GetClipper(s, &clipper));
    MEASURE(IDirectDrawSurface_GetColorKey, IDirectDrawSurface_GetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface_GetDC, IDirectDrawSurface_GetDC(s, &dc));
    MEASURE(IDirectDrawSurface_ReleaseDC, IDirectDrawSurface_ReleaseDC(s, dc));
    MEASURE(IDirectDrawSurface_GetFlipStatus, IDirectDrawSurface_GetFlipStatus(s, DDGFS_ISFLIPDONE));
    MEASURE(IDirectDrawSurface_GetOverlayPosition, IDirectDrawSurface_GetOverlayPosition(s, &x, &y));
    MEASURE(IDirectDrawSurface_GetPalette, IDirectDrawSurface_GetPalette(s, &palette));
    MEASURE(IDirectDrawSurface_GetPixelFormat, IDirectDrawSurface_GetPixelFormat(s, &format));
    MEASURE(IDirectDrawSurface_GetSurfaceDesc, IDirectDrawSurface_GetSurfaceDesc(s, &desc));
    MEASURE(IDirectDrawSurface_Initialize, IDirectDrawSurface_Initialize(s, (LPDIRECTDRAW)dd, &initial));
    MEASURE(IDirectDrawSurface_IsLost, IDirectDrawSurface_IsLost(s));
    MEASURE(IDirectDrawSurface_Lock, IDirectDrawSurface_Lock(s, NULL, &locked, DDLOCK_WAIT, NULL));
    MEASURE(IDirectDrawSurface_Unlock, IDirectDrawSurface_Unlock(s, NULL));
    MEASURE(IDirectDrawSurface_Restore, IDirectDrawSurface_Restore(s));
    MEASURE(IDirectDrawSurface_SetClipper, IDirectDrawSurface_SetClipper(s, NULL));
    MEASURE(IDirectDrawSurface_SetColorKey, IDirectDrawSurface_SetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface_SetOverlayPosition, IDirectDrawSurface_SetOverlayPosition(s, 0, 0));
    MEASURE(IDirectDrawSurface_SetPalette, IDirectDrawSurface_SetPalette(s, NULL));
    MEASURE(IDirectDrawSurface_UpdateOverlay, IDirectDrawSurface_UpdateOverlay(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface_UpdateOverlayDisplay, IDirectDrawSurface_UpdateOverlayDisplay(s, 0));
    MEASURE(IDirectDrawSurface_UpdateOverlayZOrder, IDirectDrawSurface_UpdateOverlayZOrder(s, 0, s));

    if (owner) IUnknown_Release((IUnknown *)owner);
    if (attached) IDirectDrawSurface_Release(attached);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void sweep_surface2(IDirectDraw7 *dd, IDirectDrawSurface2 *s) {
    RECT rect = { 0, 0, 1, 1 };
    DDCOLORKEY key = { 0, 0 };
    IDirectDrawSurface2 *attached = NULL;
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    HDC dc = NULL; LONG x = 0, y = 0;
    DDSCAPS caps; memset(&caps, 0, sizeof caps);
    DDSURFACEDESC desc, initial, locked, replacement;
    init_desc1(&desc); init_desc1(&initial); init_desc1(&locked); init_desc1(&replacement);
    replacement.dwSize = 0;
    DDPIXELFORMAT format; memset(&format, 0, sizeof format); format.dwSize = sizeof format;
    void *owner = NULL;

    MEASURE(IDirectDrawSurface2_AddAttachedSurface, IDirectDrawSurface2_AddAttachedSurface(s, s));
    MEASURE(IDirectDrawSurface2_AddOverlayDirtyRect, IDirectDrawSurface2_AddOverlayDirtyRect(s, &rect));
    MEASURE(IDirectDrawSurface2_Blt, IDirectDrawSurface2_Blt(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface2_BltBatch, IDirectDrawSurface2_BltBatch(s, NULL, 0, 0));
    MEASURE(IDirectDrawSurface2_BltFast, IDirectDrawSurface2_BltFast(s, 0, 0, s, &rect, 0));
    MEASURE(IDirectDrawSurface2_DeleteAttachedSurface, IDirectDrawSurface2_DeleteAttachedSurface(s, 0, s));
    MEASURE(IDirectDrawSurface2_EnumAttachedSurfaces, IDirectDrawSurface2_EnumAttachedSurfaces(s, NULL, surface_cb1));
    MEASURE(IDirectDrawSurface2_EnumOverlayZOrders, IDirectDrawSurface2_EnumOverlayZOrders(s, 0, NULL, surface_cb1));
    MEASURE(IDirectDrawSurface2_Flip, IDirectDrawSurface2_Flip(s, NULL, 0));
    MEASURE(IDirectDrawSurface2_GetAttachedSurface, IDirectDrawSurface2_GetAttachedSurface(s, &caps, &attached));
    MEASURE(IDirectDrawSurface2_GetBltStatus, IDirectDrawSurface2_GetBltStatus(s, DDGBS_ISBLTDONE));
    MEASURE(IDirectDrawSurface2_GetCaps, IDirectDrawSurface2_GetCaps(s, &caps));
    MEASURE(IDirectDrawSurface2_GetClipper, IDirectDrawSurface2_GetClipper(s, &clipper));
    MEASURE(IDirectDrawSurface2_GetColorKey, IDirectDrawSurface2_GetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface2_GetDC, IDirectDrawSurface2_GetDC(s, &dc));
    MEASURE(IDirectDrawSurface2_ReleaseDC, IDirectDrawSurface2_ReleaseDC(s, dc));
    MEASURE(IDirectDrawSurface2_GetFlipStatus, IDirectDrawSurface2_GetFlipStatus(s, DDGFS_ISFLIPDONE));
    MEASURE(IDirectDrawSurface2_GetOverlayPosition, IDirectDrawSurface2_GetOverlayPosition(s, &x, &y));
    MEASURE(IDirectDrawSurface2_GetPalette, IDirectDrawSurface2_GetPalette(s, &palette));
    MEASURE(IDirectDrawSurface2_GetPixelFormat, IDirectDrawSurface2_GetPixelFormat(s, &format));
    MEASURE(IDirectDrawSurface2_GetSurfaceDesc, IDirectDrawSurface2_GetSurfaceDesc(s, &desc));
    MEASURE(IDirectDrawSurface2_Initialize, IDirectDrawSurface2_Initialize(s, (LPDIRECTDRAW)dd, &initial));
    MEASURE(IDirectDrawSurface2_IsLost, IDirectDrawSurface2_IsLost(s));
    MEASURE(IDirectDrawSurface2_Lock, IDirectDrawSurface2_Lock(s, NULL, &locked, DDLOCK_WAIT, NULL));
    MEASURE(IDirectDrawSurface2_Unlock, IDirectDrawSurface2_Unlock(s, NULL));
    MEASURE(IDirectDrawSurface2_Restore, IDirectDrawSurface2_Restore(s));
    MEASURE(IDirectDrawSurface2_SetClipper, IDirectDrawSurface2_SetClipper(s, NULL));
    MEASURE(IDirectDrawSurface2_SetColorKey, IDirectDrawSurface2_SetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface2_SetOverlayPosition, IDirectDrawSurface2_SetOverlayPosition(s, 0, 0));
    MEASURE(IDirectDrawSurface2_SetPalette, IDirectDrawSurface2_SetPalette(s, NULL));
    MEASURE(IDirectDrawSurface2_UpdateOverlay, IDirectDrawSurface2_UpdateOverlay(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface2_UpdateOverlayDisplay, IDirectDrawSurface2_UpdateOverlayDisplay(s, 0));
    MEASURE(IDirectDrawSurface2_UpdateOverlayZOrder, IDirectDrawSurface2_UpdateOverlayZOrder(s, 0, s));
    MEASURE(IDirectDrawSurface2_GetDDInterface, IDirectDrawSurface2_GetDDInterface(s, &owner));
    MEASURE(IDirectDrawSurface2_PageLock, IDirectDrawSurface2_PageLock(s, 0));
    MEASURE(IDirectDrawSurface2_PageUnlock, IDirectDrawSurface2_PageUnlock(s, 0));

    if (owner) IUnknown_Release((IUnknown *)owner);
    if (attached) IDirectDrawSurface2_Release(attached);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void sweep_surface3(IDirectDraw7 *dd, IDirectDrawSurface3 *s) {
    RECT rect = { 0, 0, 1, 1 };
    DDCOLORKEY key = { 0, 0 };
    IDirectDrawSurface3 *attached = NULL;
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    HDC dc = NULL; LONG x = 0, y = 0;
    DDSCAPS caps; memset(&caps, 0, sizeof caps);
    DDSURFACEDESC desc, initial, locked, replacement;
    init_desc1(&desc); init_desc1(&initial); init_desc1(&locked); init_desc1(&replacement);
    replacement.dwSize = 0;
    DDPIXELFORMAT format; memset(&format, 0, sizeof format); format.dwSize = sizeof format;
    void *owner = NULL;

    MEASURE(IDirectDrawSurface3_AddAttachedSurface, IDirectDrawSurface3_AddAttachedSurface(s, s));
    MEASURE(IDirectDrawSurface3_AddOverlayDirtyRect, IDirectDrawSurface3_AddOverlayDirtyRect(s, &rect));
    MEASURE(IDirectDrawSurface3_Blt, IDirectDrawSurface3_Blt(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface3_BltBatch, IDirectDrawSurface3_BltBatch(s, NULL, 0, 0));
    MEASURE(IDirectDrawSurface3_BltFast, IDirectDrawSurface3_BltFast(s, 0, 0, s, &rect, 0));
    MEASURE(IDirectDrawSurface3_DeleteAttachedSurface, IDirectDrawSurface3_DeleteAttachedSurface(s, 0, s));
    MEASURE(IDirectDrawSurface3_EnumAttachedSurfaces, IDirectDrawSurface3_EnumAttachedSurfaces(s, NULL, surface_cb1));
    MEASURE(IDirectDrawSurface3_EnumOverlayZOrders, IDirectDrawSurface3_EnumOverlayZOrders(s, 0, NULL, surface_cb1));
    MEASURE(IDirectDrawSurface3_Flip, IDirectDrawSurface3_Flip(s, NULL, 0));
    MEASURE(IDirectDrawSurface3_GetAttachedSurface, IDirectDrawSurface3_GetAttachedSurface(s, &caps, &attached));
    MEASURE(IDirectDrawSurface3_GetBltStatus, IDirectDrawSurface3_GetBltStatus(s, DDGBS_ISBLTDONE));
    MEASURE(IDirectDrawSurface3_GetCaps, IDirectDrawSurface3_GetCaps(s, &caps));
    MEASURE(IDirectDrawSurface3_GetClipper, IDirectDrawSurface3_GetClipper(s, &clipper));
    MEASURE(IDirectDrawSurface3_GetColorKey, IDirectDrawSurface3_GetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface3_GetDC, IDirectDrawSurface3_GetDC(s, &dc));
    MEASURE(IDirectDrawSurface3_ReleaseDC, IDirectDrawSurface3_ReleaseDC(s, dc));
    MEASURE(IDirectDrawSurface3_GetFlipStatus, IDirectDrawSurface3_GetFlipStatus(s, DDGFS_ISFLIPDONE));
    MEASURE(IDirectDrawSurface3_GetOverlayPosition, IDirectDrawSurface3_GetOverlayPosition(s, &x, &y));
    MEASURE(IDirectDrawSurface3_GetPalette, IDirectDrawSurface3_GetPalette(s, &palette));
    MEASURE(IDirectDrawSurface3_GetPixelFormat, IDirectDrawSurface3_GetPixelFormat(s, &format));
    MEASURE(IDirectDrawSurface3_GetSurfaceDesc, IDirectDrawSurface3_GetSurfaceDesc(s, &desc));
    MEASURE(IDirectDrawSurface3_Initialize, IDirectDrawSurface3_Initialize(s, (LPDIRECTDRAW)dd, &initial));
    MEASURE(IDirectDrawSurface3_IsLost, IDirectDrawSurface3_IsLost(s));
    MEASURE(IDirectDrawSurface3_Lock, IDirectDrawSurface3_Lock(s, NULL, &locked, DDLOCK_WAIT, NULL));
    MEASURE(IDirectDrawSurface3_Unlock, IDirectDrawSurface3_Unlock(s, NULL));
    MEASURE(IDirectDrawSurface3_Restore, IDirectDrawSurface3_Restore(s));
    MEASURE(IDirectDrawSurface3_SetClipper, IDirectDrawSurface3_SetClipper(s, NULL));
    MEASURE(IDirectDrawSurface3_SetColorKey, IDirectDrawSurface3_SetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface3_SetOverlayPosition, IDirectDrawSurface3_SetOverlayPosition(s, 0, 0));
    MEASURE(IDirectDrawSurface3_SetPalette, IDirectDrawSurface3_SetPalette(s, NULL));
    MEASURE(IDirectDrawSurface3_UpdateOverlay, IDirectDrawSurface3_UpdateOverlay(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface3_UpdateOverlayDisplay, IDirectDrawSurface3_UpdateOverlayDisplay(s, 0));
    MEASURE(IDirectDrawSurface3_UpdateOverlayZOrder, IDirectDrawSurface3_UpdateOverlayZOrder(s, 0, s));
    MEASURE(IDirectDrawSurface3_GetDDInterface, IDirectDrawSurface3_GetDDInterface(s, &owner));
    MEASURE(IDirectDrawSurface3_PageLock, IDirectDrawSurface3_PageLock(s, 0));
    MEASURE(IDirectDrawSurface3_PageUnlock, IDirectDrawSurface3_PageUnlock(s, 0));
    MEASURE(IDirectDrawSurface3_SetSurfaceDesc, IDirectDrawSurface3_SetSurfaceDesc(s, &replacement, 0));

    if (owner) IUnknown_Release((IUnknown *)owner);
    if (attached) IDirectDrawSurface3_Release(attached);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void sweep_surface4(IDirectDraw7 *dd, IDirectDrawSurface4 *s) {
    RECT rect = { 0, 0, 1, 1 };
    DDCOLORKEY key = { 0, 0 };
    IDirectDrawSurface4 *attached = NULL;
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    HDC dc = NULL; LONG x = 0, y = 0;
    DDSCAPS2 caps; memset(&caps, 0, sizeof caps);
    DDSURFACEDESC2 desc, initial, locked, replacement;
    init_desc2(&desc); init_desc2(&initial); init_desc2(&locked); init_desc2(&replacement);
    replacement.dwSize = 0;
    DDPIXELFORMAT format; memset(&format, 0, sizeof format); format.dwSize = sizeof format;
    void *owner = NULL;

    MEASURE(IDirectDrawSurface4_AddAttachedSurface, IDirectDrawSurface4_AddAttachedSurface(s, s));
    MEASURE(IDirectDrawSurface4_AddOverlayDirtyRect, IDirectDrawSurface4_AddOverlayDirtyRect(s, &rect));
    MEASURE(IDirectDrawSurface4_Blt, IDirectDrawSurface4_Blt(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface4_BltBatch, IDirectDrawSurface4_BltBatch(s, NULL, 0, 0));
    MEASURE(IDirectDrawSurface4_BltFast, IDirectDrawSurface4_BltFast(s, 0, 0, s, &rect, 0));
    MEASURE(IDirectDrawSurface4_DeleteAttachedSurface, IDirectDrawSurface4_DeleteAttachedSurface(s, 0, s));
    MEASURE(IDirectDrawSurface4_EnumAttachedSurfaces, IDirectDrawSurface4_EnumAttachedSurfaces(s, NULL, surface_cb4));
    MEASURE(IDirectDrawSurface4_EnumOverlayZOrders, IDirectDrawSurface4_EnumOverlayZOrders(s, 0, NULL, surface_cb4));
    MEASURE(IDirectDrawSurface4_Flip, IDirectDrawSurface4_Flip(s, NULL, 0));
    MEASURE(IDirectDrawSurface4_GetAttachedSurface, IDirectDrawSurface4_GetAttachedSurface(s, &caps, &attached));
    MEASURE(IDirectDrawSurface4_GetBltStatus, IDirectDrawSurface4_GetBltStatus(s, DDGBS_ISBLTDONE));
    MEASURE(IDirectDrawSurface4_GetCaps, IDirectDrawSurface4_GetCaps(s, &caps));
    MEASURE(IDirectDrawSurface4_GetClipper, IDirectDrawSurface4_GetClipper(s, &clipper));
    MEASURE(IDirectDrawSurface4_GetColorKey, IDirectDrawSurface4_GetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface4_GetDC, IDirectDrawSurface4_GetDC(s, &dc));
    MEASURE(IDirectDrawSurface4_ReleaseDC, IDirectDrawSurface4_ReleaseDC(s, dc));
    MEASURE(IDirectDrawSurface4_GetFlipStatus, IDirectDrawSurface4_GetFlipStatus(s, DDGFS_ISFLIPDONE));
    MEASURE(IDirectDrawSurface4_GetOverlayPosition, IDirectDrawSurface4_GetOverlayPosition(s, &x, &y));
    MEASURE(IDirectDrawSurface4_GetPalette, IDirectDrawSurface4_GetPalette(s, &palette));
    MEASURE(IDirectDrawSurface4_GetPixelFormat, IDirectDrawSurface4_GetPixelFormat(s, &format));
    MEASURE(IDirectDrawSurface4_GetSurfaceDesc, IDirectDrawSurface4_GetSurfaceDesc(s, &desc));
    MEASURE(IDirectDrawSurface4_Initialize, IDirectDrawSurface4_Initialize(s, (LPDIRECTDRAW)dd, &initial));
    MEASURE(IDirectDrawSurface4_IsLost, IDirectDrawSurface4_IsLost(s));
    MEASURE(IDirectDrawSurface4_Lock, IDirectDrawSurface4_Lock(s, NULL, &locked, DDLOCK_WAIT, NULL));
    MEASURE(IDirectDrawSurface4_Unlock, IDirectDrawSurface4_Unlock(s, NULL));
    MEASURE(IDirectDrawSurface4_Restore, IDirectDrawSurface4_Restore(s));
    MEASURE(IDirectDrawSurface4_SetClipper, IDirectDrawSurface4_SetClipper(s, NULL));
    MEASURE(IDirectDrawSurface4_SetColorKey, IDirectDrawSurface4_SetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface4_SetOverlayPosition, IDirectDrawSurface4_SetOverlayPosition(s, 0, 0));
    MEASURE(IDirectDrawSurface4_SetPalette, IDirectDrawSurface4_SetPalette(s, NULL));
    MEASURE(IDirectDrawSurface4_UpdateOverlay, IDirectDrawSurface4_UpdateOverlay(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface4_UpdateOverlayDisplay, IDirectDrawSurface4_UpdateOverlayDisplay(s, 0));
    MEASURE(IDirectDrawSurface4_UpdateOverlayZOrder, IDirectDrawSurface4_UpdateOverlayZOrder(s, 0, s));
    MEASURE(IDirectDrawSurface4_GetDDInterface, IDirectDrawSurface4_GetDDInterface(s, &owner));
    MEASURE(IDirectDrawSurface4_PageLock, IDirectDrawSurface4_PageLock(s, 0));
    MEASURE(IDirectDrawSurface4_PageUnlock, IDirectDrawSurface4_PageUnlock(s, 0));
    MEASURE(IDirectDrawSurface4_SetSurfaceDesc, IDirectDrawSurface4_SetSurfaceDesc(s, &replacement, 0));
    DWORD private_value = 0x6b7a, private_out = 0, private_size = sizeof private_value, uniqueness = 0;
    MEASURE(IDirectDrawSurface4_SetPrivateData, IDirectDrawSurface4_SetPrivateData(s, &IID_IDirectDrawClipper, &private_value, sizeof private_value, 0));
    MEASURE(IDirectDrawSurface4_GetPrivateData, IDirectDrawSurface4_GetPrivateData(s, &IID_IDirectDrawClipper, &private_out, &private_size));
    MEASURE(IDirectDrawSurface4_FreePrivateData, IDirectDrawSurface4_FreePrivateData(s, &IID_IDirectDrawClipper));
    MEASURE(IDirectDrawSurface4_GetUniquenessValue, IDirectDrawSurface4_GetUniquenessValue(s, &uniqueness));
    MEASURE(IDirectDrawSurface4_ChangeUniquenessValue, IDirectDrawSurface4_ChangeUniquenessValue(s));

    if (owner) IUnknown_Release((IUnknown *)owner);
    if (attached) IDirectDrawSurface4_Release(attached);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void sweep_surface7(IDirectDraw7 *dd, IDirectDrawSurface7 *s) {
    RECT rect = { 0, 0, 1, 1 };
    DDCOLORKEY key = { 0, 0 };
    IDirectDrawSurface7 *attached = NULL;
    IDirectDrawClipper *clipper = NULL;
    IDirectDrawPalette *palette = NULL;
    HDC dc = NULL; LONG x = 0, y = 0;
    DDSCAPS2 caps; memset(&caps, 0, sizeof caps);
    DDSURFACEDESC2 desc, initial, locked, replacement;
    init_desc2(&desc); init_desc2(&initial); init_desc2(&locked); init_desc2(&replacement);
    replacement.dwSize = 0;
    DDPIXELFORMAT format; memset(&format, 0, sizeof format); format.dwSize = sizeof format;
    void *owner = NULL;

    MEASURE(IDirectDrawSurface7_AddAttachedSurface, IDirectDrawSurface7_AddAttachedSurface(s, s));
    MEASURE(IDirectDrawSurface7_AddOverlayDirtyRect, IDirectDrawSurface7_AddOverlayDirtyRect(s, &rect));
    MEASURE(IDirectDrawSurface7_Blt, IDirectDrawSurface7_Blt(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface7_BltBatch, IDirectDrawSurface7_BltBatch(s, NULL, 0, 0));
    MEASURE(IDirectDrawSurface7_BltFast, IDirectDrawSurface7_BltFast(s, 0, 0, s, &rect, 0));
    MEASURE(IDirectDrawSurface7_DeleteAttachedSurface, IDirectDrawSurface7_DeleteAttachedSurface(s, 0, s));
    MEASURE(IDirectDrawSurface7_EnumAttachedSurfaces, IDirectDrawSurface7_EnumAttachedSurfaces(s, NULL, surface_cb7));
    MEASURE(IDirectDrawSurface7_EnumOverlayZOrders, IDirectDrawSurface7_EnumOverlayZOrders(s, 0, NULL, surface_cb7));
    MEASURE(IDirectDrawSurface7_Flip, IDirectDrawSurface7_Flip(s, NULL, 0));
    MEASURE(IDirectDrawSurface7_GetAttachedSurface, IDirectDrawSurface7_GetAttachedSurface(s, &caps, &attached));
    MEASURE(IDirectDrawSurface7_GetBltStatus, IDirectDrawSurface7_GetBltStatus(s, DDGBS_ISBLTDONE));
    MEASURE(IDirectDrawSurface7_GetCaps, IDirectDrawSurface7_GetCaps(s, &caps));
    MEASURE(IDirectDrawSurface7_GetClipper, IDirectDrawSurface7_GetClipper(s, &clipper));
    MEASURE(IDirectDrawSurface7_GetColorKey, IDirectDrawSurface7_GetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface7_GetDC, IDirectDrawSurface7_GetDC(s, &dc));
    MEASURE(IDirectDrawSurface7_ReleaseDC, IDirectDrawSurface7_ReleaseDC(s, dc));
    MEASURE(IDirectDrawSurface7_GetFlipStatus, IDirectDrawSurface7_GetFlipStatus(s, DDGFS_ISFLIPDONE));
    MEASURE(IDirectDrawSurface7_GetOverlayPosition, IDirectDrawSurface7_GetOverlayPosition(s, &x, &y));
    MEASURE(IDirectDrawSurface7_GetPalette, IDirectDrawSurface7_GetPalette(s, &palette));
    MEASURE(IDirectDrawSurface7_GetPixelFormat, IDirectDrawSurface7_GetPixelFormat(s, &format));
    MEASURE(IDirectDrawSurface7_GetSurfaceDesc, IDirectDrawSurface7_GetSurfaceDesc(s, &desc));
    MEASURE(IDirectDrawSurface7_Initialize, IDirectDrawSurface7_Initialize(s, (LPDIRECTDRAW)dd, &initial));
    MEASURE(IDirectDrawSurface7_IsLost, IDirectDrawSurface7_IsLost(s));
    MEASURE(IDirectDrawSurface7_Lock, IDirectDrawSurface7_Lock(s, NULL, &locked, DDLOCK_WAIT, NULL));
    MEASURE(IDirectDrawSurface7_Unlock, IDirectDrawSurface7_Unlock(s, NULL));
    MEASURE(IDirectDrawSurface7_Restore, IDirectDrawSurface7_Restore(s));
    MEASURE(IDirectDrawSurface7_SetClipper, IDirectDrawSurface7_SetClipper(s, NULL));
    MEASURE(IDirectDrawSurface7_SetColorKey, IDirectDrawSurface7_SetColorKey(s, DDCKEY_SRCBLT, &key));
    MEASURE(IDirectDrawSurface7_SetOverlayPosition, IDirectDrawSurface7_SetOverlayPosition(s, 0, 0));
    MEASURE(IDirectDrawSurface7_SetPalette, IDirectDrawSurface7_SetPalette(s, NULL));
    MEASURE(IDirectDrawSurface7_UpdateOverlay, IDirectDrawSurface7_UpdateOverlay(s, &rect, s, &rect, 0, NULL));
    MEASURE(IDirectDrawSurface7_UpdateOverlayDisplay, IDirectDrawSurface7_UpdateOverlayDisplay(s, 0));
    MEASURE(IDirectDrawSurface7_UpdateOverlayZOrder, IDirectDrawSurface7_UpdateOverlayZOrder(s, 0, s));
    MEASURE(IDirectDrawSurface7_GetDDInterface, IDirectDrawSurface7_GetDDInterface(s, &owner));
    MEASURE(IDirectDrawSurface7_PageLock, IDirectDrawSurface7_PageLock(s, 0));
    MEASURE(IDirectDrawSurface7_PageUnlock, IDirectDrawSurface7_PageUnlock(s, 0));
    MEASURE(IDirectDrawSurface7_SetSurfaceDesc, IDirectDrawSurface7_SetSurfaceDesc(s, &replacement, 0));
    DWORD private_value = 0x6b7a, private_out = 0, private_size = sizeof private_value, uniqueness = 0;
    MEASURE(IDirectDrawSurface7_SetPrivateData, IDirectDrawSurface7_SetPrivateData(s, &IID_IDirectDrawClipper, &private_value, sizeof private_value, 0));
    MEASURE(IDirectDrawSurface7_GetPrivateData, IDirectDrawSurface7_GetPrivateData(s, &IID_IDirectDrawClipper, &private_out, &private_size));
    MEASURE(IDirectDrawSurface7_FreePrivateData, IDirectDrawSurface7_FreePrivateData(s, &IID_IDirectDrawClipper));
    MEASURE(IDirectDrawSurface7_GetUniquenessValue, IDirectDrawSurface7_GetUniquenessValue(s, &uniqueness));
    MEASURE(IDirectDrawSurface7_ChangeUniquenessValue, IDirectDrawSurface7_ChangeUniquenessValue(s));

    if (owner) IUnknown_Release((IUnknown *)owner);
    if (attached) IDirectDrawSurface7_Release(attached);
    if (palette) IDirectDrawPalette_Release(palette);
    if (clipper) IDirectDrawClipper_Release(clipper);
}

static void sweep_surface_versions(IDirectDraw7 *dd) {
    IDirectDraw7_SetCooperativeLevel(dd, GetDesktopWindow(), DDSCL_NORMAL);
    {
        IDirectDrawSurface7 *base = make_surface7(dd, DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY, 0);
        if (base) {
            IDirectDrawSurface *surface = NULL;
            IDirectDrawSurface7_QueryInterface(base, &IID_IDirectDrawSurface, (void **)&surface);
            if (surface) { sweep_surface1(dd, surface); IDirectDrawSurface_Release(surface); }
            IDirectDrawSurface7_Release(base);
        }
    }
    {
        IDirectDrawSurface7 *base = make_surface7(dd, DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY, 0);
        if (base) {
            IDirectDrawSurface2 *surface = NULL;
            IDirectDrawSurface7_QueryInterface(base, &IID_IDirectDrawSurface2, (void **)&surface);
            if (surface) { sweep_surface2(dd, surface); IDirectDrawSurface2_Release(surface); }
            IDirectDrawSurface7_Release(base);
        }
    }
    {
        IDirectDrawSurface7 *base = make_surface7(dd, DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY, 0);
        if (base) {
            IDirectDrawSurface3 *surface = NULL;
            IDirectDrawSurface7_QueryInterface(base, &IID_IDirectDrawSurface3, (void **)&surface);
            if (surface) { sweep_surface3(dd, surface); IDirectDrawSurface3_Release(surface); }
            IDirectDrawSurface7_Release(base);
        }
    }
    {
        IDirectDrawSurface7 *base = make_surface7(dd, DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY, 0);
        if (base) {
            IDirectDrawSurface4 *surface = NULL;
            IDirectDrawSurface7_QueryInterface(base, &IID_IDirectDrawSurface4, (void **)&surface);
            if (surface) { sweep_surface4(dd, surface); IDirectDrawSurface4_Release(surface); }
            IDirectDrawSurface7_Release(base);
        }
    }
    {
        IDirectDrawSurface7 *surface = make_surface7(dd, DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY, 0);
        if (surface) { sweep_surface7(dd, surface); IDirectDrawSurface7_Release(surface); }
    }
}

static void sweep_helper_objects(IDirectDraw7 *dd) {
    PALETTEENTRY entries[256] = { 0 };
    IDirectDrawPalette *palette = NULL;
    if (SUCCEEDED(IDirectDraw7_CreatePalette(dd, DDPCAPS_8BIT | DDPCAPS_ALLOW256, entries, &palette, NULL)) && palette) {
        DWORD caps = 0;
        MEASURE(IDirectDrawPalette_GetCaps, IDirectDrawPalette_GetCaps(palette, &caps));
        MEASURE(IDirectDrawPalette_GetEntries, IDirectDrawPalette_GetEntries(palette, 0, 0, 1, entries));
        MEASURE(IDirectDrawPalette_Initialize, IDirectDrawPalette_Initialize(palette, (LPDIRECTDRAW)dd, 0, entries));
        MEASURE(IDirectDrawPalette_SetEntries, IDirectDrawPalette_SetEntries(palette, 0, 0, 1, entries));
        IDirectDrawPalette_Release(palette);
    }
    IDirectDrawClipper *clipper = NULL;
    if (SUCCEEDED(IDirectDraw7_CreateClipper(dd, 0, &clipper, NULL)) && clipper) {
        RECT rect = { 0, 0, 1, 1 };
        DWORD size = 0;
        WINBOOL changed = 0;
        HWND hwnd = NULL;
        MEASURE(IDirectDrawClipper_GetClipList, IDirectDrawClipper_GetClipList(clipper, &rect, NULL, &size));
        MEASURE(IDirectDrawClipper_GetHWnd, IDirectDrawClipper_GetHWnd(clipper, &hwnd));
        MEASURE(IDirectDrawClipper_Initialize, IDirectDrawClipper_Initialize(clipper, (LPDIRECTDRAW)dd, 0));
        MEASURE(IDirectDrawClipper_IsClipListChanged, IDirectDrawClipper_IsClipListChanged(clipper, &changed));
        MEASURE(IDirectDrawClipper_SetClipList, IDirectDrawClipper_SetClipList(clipper, NULL, 0));
        MEASURE(IDirectDrawClipper_SetHWnd, IDirectDrawClipper_SetHWnd(clipper, 0, GetDesktopWindow()));
        IDirectDrawClipper_Release(clipper);
    }
    IDirectDrawSurface7 *surface = make_surface7(dd, DDSCAPS_OFFSCREENPLAIN | DDSCAPS_SYSTEMMEMORY, 0);
    if (surface) {
        IDirectDrawGammaControl *gamma = NULL;
        if (SUCCEEDED(IDirectDrawSurface7_QueryInterface(surface, &IID_IDirectDrawGammaControl, (void **)&gamma)) && gamma) {
            DDGAMMARAMP ramp;
            for (int i = 0; i < 256; i++) ramp.red[i] = ramp.green[i] = ramp.blue[i] = (unsigned short)(i * 257);
            MEASURE(IDirectDrawGammaControl_GetGammaRamp, IDirectDrawGammaControl_GetGammaRamp(gamma, 0, &ramp));
            MEASURE(IDirectDrawGammaControl_SetGammaRamp, IDirectDrawGammaControl_SetGammaRamp(gamma, 0, &ramp));
            IDirectDrawGammaControl_Release(gamma);
        }
        IDirectDrawColorControl *color = NULL;
        if (SUCCEEDED(IDirectDrawSurface7_QueryInterface(surface, &IID_IDirectDrawColorControl, (void **)&color)) && color) {
            DDCOLORCONTROL control;
            memset(&control, 0, sizeof control); control.dwSize = sizeof control;
            MEASURE(IDirectDrawColorControl_GetColorControls, IDirectDrawColorControl_GetColorControls(color, &control));
            control.dwFlags = 0;
            MEASURE(IDirectDrawColorControl_SetColorControls, IDirectDrawColorControl_SetColorControls(color, &control));
            IDirectDrawColorControl_Release(color);
        }
        IDirectDrawSurface7_Release(surface);
    }
}

static HRESULT CALLBACK video_port_enum_cb(void *caps, void *context) {
    (void)caps; (void)context;
    return DDENUMRET_CANCEL;
}

static void sweep_texture_priority(IDirectDraw7 *dd) {
    /* Managed textures are a legacy x86 path here. The x64 implementation returns a
     * partially initialized object with E_NOINTERFACE and dereferences a missing texture
     * object in these slots, so only a successful creation is exercised (and not on x64). */
    DDSURFACEDESC2 desc;
    memset(&desc, 0, sizeof desc);
    desc.dwSize = sizeof desc;
    desc.dwFlags = DDSD_CAPS | DDSD_WIDTH | DDSD_HEIGHT | DDSD_MIPMAPCOUNT;
    desc.dwWidth = 4;
    desc.dwHeight = 4;
    desc.dwMipMapCount = 3;
    desc.ddsCaps.dwCaps = DDSCAPS_TEXTURE | DDSCAPS_MIPMAP | DDSCAPS_COMPLEX;
    desc.ddsCaps.dwCaps2 = DDSCAPS2_TEXTUREMANAGE;
    IDirectDrawSurface7 *surface = NULL;
    HRESULT created = IDirectDraw7_CreateSurface(dd, &desc, &surface, NULL);
#if !defined(_WIN64)
    if (SUCCEEDED(created) && surface) {
        DWORD priority = 0, lod = 0;
        MEASURE(IDirectDrawSurface7_SetPriority, IDirectDrawSurface7_SetPriority(surface, 1));
        MEASURE(IDirectDrawSurface7_GetPriority, IDirectDrawSurface7_GetPriority(surface, &priority));
        MEASURE(IDirectDrawSurface7_SetLOD, IDirectDrawSurface7_SetLOD(surface, 0));
        MEASURE(IDirectDrawSurface7_GetLOD, IDirectDrawSurface7_GetLOD(surface, &lod));
    }
#endif
    if (surface) IDirectDrawSurface7_Release(surface);
}

static void sweep_video_container(IDirectDraw7 *dd) {
    void *container = NULL;
    HRESULT hr = IDirectDraw7_QueryInterface(dd, &IID_DDVIDEOPORTCONTAINER_SWEEP, &container);
    if (FAILED(hr) || !container) return;
    DDVideoPortDescSweep desc;
    memset(&desc, 0, sizeof desc);
    desc.size = sizeof desc;
    desc.field_width = 1;
    desc.vbi_width = 1;
    desc.field_height = 1;
    desc.microseconds_per_field = 16000;
    desc.max_pixels_per_second = 1;
    desc.connect.size = sizeof desc.connect;
    desc.connect.port_width = 1;
    void *port = NULL;
    MEASURE(IDDVideoPortContainer_CreateVideoPort, IDDVideoPortContainer_CreateVideoPort(container, 0, &desc, &port, NULL));
    MEASURE(IDDVideoPortContainer_EnumVideoPorts, IDDVideoPortContainer_EnumVideoPorts(container, 0, NULL, NULL, video_port_enum_cb));
    DWORD connect_count = 0;
    unsigned char connects[256] = { 0 };
    MEASURE(IDDVideoPortContainer_GetVideoPortConnectInfo, IDDVideoPortContainer_GetVideoPortConnectInfo(container, 0, &connect_count, connects));
    DDVideoPortStatusSweep status;
    memset(&status, 0, sizeof status);
    status.size = sizeof status;
    MEASURE(IDDVideoPortContainer_QueryVideoPortStatus, IDDVideoPortContainer_QueryVideoPortStatus(container, 0, &status));
    if (port) IUnknown_Release((IUnknown *)port);
    IUnknown_Release((IUnknown *)container);
}

int main(void) {
    MEASURE(DirectDrawEnumerateA, DirectDrawEnumerateA(device_cb_a, NULL));
    MEASURE(DirectDrawEnumerateW, DirectDrawEnumerateW(device_cb_w, NULL));
    MEASURE(DirectDrawEnumerateExA, DirectDrawEnumerateExA(device_ex_cb_a, NULL, 0));
    MEASURE(DirectDrawEnumerateExW, DirectDrawEnumerateExW(device_ex_cb_w, NULL, 0));
    IDirectDrawClipper *created_clipper = NULL;
    MEASURE(DirectDrawCreateClipper, DirectDrawCreateClipper(0, &created_clipper, NULL));
    if (created_clipper) IDirectDrawClipper_Release(created_clipper);
    IDirectDraw7 *created7 = NULL;
    MEASURE(DirectDrawCreateEx, DirectDrawCreateEx(NULL, (void **)&created7, &IID_IDirectDraw7, NULL));
    IDirectDraw *dd1 = NULL;
    MEASURE(DirectDrawCreate, DirectDrawCreate(NULL, &dd1, NULL));
    if (dd1) {
        IDirectDraw2 *dd2 = NULL;
        IDirectDraw4 *dd4 = NULL;
        IDirectDraw7 *dd7 = NULL;
        IDirectDraw_QueryInterface(dd1, &IID_IDirectDraw2, (void **)&dd2);
        IDirectDraw_QueryInterface(dd1, &IID_IDirectDraw4, (void **)&dd4);
        IDirectDraw_QueryInterface(dd1, &IID_IDirectDraw7, (void **)&dd7);
        object_IDirectDraw(dd1);
        if (dd2) object_IDirectDraw2(dd2);
        if (dd4) object_IDirectDraw4(dd4);
        if (dd7) object_IDirectDraw7(dd7);
        if (dd7) IDirectDraw7_Release(dd7);
        if (dd4) IDirectDraw4_Release(dd4);
        if (dd2) IDirectDraw2_Release(dd2);
        IDirectDraw_Release(dd1);
    }
    if (created7) {
        sweep_surface_versions(created7);
        sweep_helper_objects(created7);
        sweep_texture_priority(created7);
        sweep_video_container(created7);
        IDirectDraw7_Release(created7);
    }
    return 0;
}
