#include "core.h"
#include <d3d11.h>
#include <dxgi1_2.h>
/* DirectComposition (dcomp.dll loaded only when a case asks for it): device creation, the
 * compositor utility functions, and one canonical call of every method the pinned Win32
 * metadata declares. mingw's dcomp.h cannot be compiled as C (its overload pairs and interface
 * typedefs are C++ only), so the metadata's IIDs and vtable slots are spelled out in
 * dcompmeta.h and the calls go through vtable indices, as runner/d3d9.c does for Direct3D 8. */

#define COMPOSITION_FRAME_ID_COMPLETED 2

enum dcmp_sig {
    SIG_0, SIG_Q, SIG_DFFFF, SIG_DD, SIG_DF, SIG_P, SIG_PXP, SIG_XXXXP, SIG_PP, SIG_F, SIG_X,
    SIG_XXP, SIG_XXF, SIG_PPPP, SIG_PPXX, SIG_XX, SIG_PX, SIG_XPX, SIG_XP, SIG_XF, SIG_PXPXP,
    SIG_PPP, SIG_PPZ
};
struct dcmp_ifc { const char *name; const GUID *iid; };
struct dcmp_method { const char *api; unsigned char variant, slot, sig, anim; };
#include "dcompmeta.h"

/* ------------------------------ vtable calls ------------------------------ */

static void **dcvt(void *o) { return *(void ***)o; }
static HRESULT qi(void *o, const GUID *iid, void **out) {
    HRESULT (WINAPI *f)(void *, const GUID *, void **) = (void *)dcvt(o)[0];
    *out = NULL;
    return f(o, iid, out);
}
static void comrelease(void *o) {
    ULONG (WINAPI *f)(void *) = (void *)dcvt(o)[2];
    if (o) f(o);
}
static HRESULT call0(void *o, int s) { HRESULT (WINAPI *f)(void *) = (void *)dcvt(o)[s]; return f(o); }
static HRESULT callF(void *o, int s, float a) { HRESULT (WINAPI *f)(void *, float) = (void *)dcvt(o)[s]; return f(o, a); }
static HRESULT callX(void *o, int s, UINT a) { HRESULT (WINAPI *f)(void *, UINT) = (void *)dcvt(o)[s]; return f(o, a); }
static HRESULT callQ(void *o, int s, UINT64 a) { HRESULT (WINAPI *f)(void *, UINT64) = (void *)dcvt(o)[s]; return f(o, a); }
static HRESULT callDD(void *o, int s, double a, double b) { HRESULT (WINAPI *f)(void *, double, double) = (void *)dcvt(o)[s]; return f(o, a, b); }
static HRESULT callDF(void *o, int s, double a, float b) { HRESULT (WINAPI *f)(void *, double, float) = (void *)dcvt(o)[s]; return f(o, a, b); }
static HRESULT callDFFFF(void *o, int s, double a, float b, float c, float d, float e) { HRESULT (WINAPI *f)(void *, double, float, float, float, float) = (void *)dcvt(o)[s]; return f(o, a, b, c, d, e); }
static HRESULT callP(void *o, int s, void *a) { HRESULT (WINAPI *f)(void *, void *) = (void *)dcvt(o)[s]; return f(o, a); }
static HRESULT callPP(void *o, int s, void *a, void *b) { HRESULT (WINAPI *f)(void *, void *, void *) = (void *)dcvt(o)[s]; return f(o, a, b); }
static HRESULT callPPP(void *o, int s, void *a, void *b, void *c) { HRESULT (WINAPI *f)(void *, void *, void *, void *) = (void *)dcvt(o)[s]; return f(o, a, b, c); }
static HRESULT callPPPP(void *o, int s, void *a, void *b, void *c, void *d) { HRESULT (WINAPI *f)(void *, void *, void *, void *, void *) = (void *)dcvt(o)[s]; return f(o, a, b, c, d); }
static HRESULT callPXP(void *o, int s, void *a, UINT b, void *c) { HRESULT (WINAPI *f)(void *, void *, UINT, void *) = (void *)dcvt(o)[s]; return f(o, a, b, c); }
static HRESULT callPXPXP(void *o, int s, void *a, UINT b, void *c, UINT d, void *e) { HRESULT (WINAPI *f)(void *, void *, UINT, void *, UINT, void *) = (void *)dcvt(o)[s]; return f(o, a, b, c, d, e); }
static HRESULT callPPXX(void *o, int s, void *a, void *b, UINT c, UINT d) { HRESULT (WINAPI *f)(void *, void *, void *, UINT, UINT) = (void *)dcvt(o)[s]; return f(o, a, b, c, d); }
static HRESULT callXX(void *o, int s, UINT a, UINT b) { HRESULT (WINAPI *f)(void *, UINT, UINT) = (void *)dcvt(o)[s]; return f(o, a, b); }
static HRESULT callXXP(void *o, int s, UINT a, UINT b, void *c) { HRESULT (WINAPI *f)(void *, UINT, UINT, void *) = (void *)dcvt(o)[s]; return f(o, a, b, c); }
static HRESULT callXXF(void *o, int s, UINT a, UINT b, float c) { HRESULT (WINAPI *f)(void *, UINT, UINT, float) = (void *)dcvt(o)[s]; return f(o, a, b, c); }
static HRESULT callXXXXP(void *o, int s, UINT a, UINT b, UINT c, UINT d, void *e) { HRESULT (WINAPI *f)(void *, UINT, UINT, UINT, UINT, void *) = (void *)dcvt(o)[s]; return f(o, a, b, c, d, e); }
static HRESULT callPX(void *o, int s, void *a, UINT b) { HRESULT (WINAPI *f)(void *, void *, UINT) = (void *)dcvt(o)[s]; return f(o, a, b); }
static HRESULT callXP(void *o, int s, UINT a, void *b) { HRESULT (WINAPI *f)(void *, UINT, void *) = (void *)dcvt(o)[s]; return f(o, a, b); }
static HRESULT callXF(void *o, int s, UINT a, float b) { HRESULT (WINAPI *f)(void *, UINT, float) = (void *)dcvt(o)[s]; return f(o, a, b); }
static HRESULT callXPX(void *o, int s, UINT a, void *b, UINT c) { HRESULT (WINAPI *f)(void *, UINT, void *, UINT) = (void *)dcvt(o)[s]; return f(o, a, b, c); }
static HRESULT callPPZ(void *o, int s, void *a, void *b, size_t c) { HRESULT (WINAPI *f)(void *, void *, void *, size_t) = (void *)dcvt(o)[s]; return f(o, a, b, c); }

/* ------------------------------ process state ------------------------------ */

static HMODULE dcompdll;
static HRESULT (WINAPI *create1)(void *, const GUID *, void **);
static HRESULT (WINAPI *create2)(void *, const GUID *, void **);
static HRESULT (WINAPI *create3)(void *, const GUID *, void **);
static HRESULT (WINAPI *createhandle)(UINT, const void *, HANDLE *);
static HRESULT (WINAPI *getframeid)(int, UINT64 *);
static HRESULT (WINAPI *getstats)(UINT64, void *, UINT, void *, UINT *);
static HRESULT (WINAPI *gettargetstats)(UINT64, const void *, void *);
static UINT (WINAPI *waitclock)(UINT, const HANDLE *, UINT);
static HRESULT (WINAPI *attachdrag)(void *, HWND, BOOL);
static HRESULT (WINAPI *attachwheel)(void *, HWND, BOOL);
static HRESULT (WINAPI *boostclock)(BOOL);

static ID3D11Device *d3d;
static ID3D11Texture2D *d3dtex;
static HRESULT d3dhr, texhr;
static HANDLE surfacehandle;
static void *owned[160];
static int nowned;

static void own(void *o) {
    if (o && nowned < (int)(sizeof owned / sizeof *owned)) owned[nowned++] = o;
}
static void *rootdev;
static const char *devcachenames[16];
static void *devcacheobjs[16];
static int ndevcache;

static void release_owned(void) {
    while (nowned) comrelease(owned[--nowned]);
    rootdev = NULL;
    ndevcache = 0;
}
static void dcomp_reset(void) {
    release_owned();
    if (d3dtex) { ID3D11Texture2D_Release(d3dtex); d3dtex = NULL; }
    if (d3d) { ID3D11Device_Release(d3d); d3d = NULL; }
    if (surfacehandle) { CloseHandle(surfacehandle); surfacehandle = NULL; }
    d3dhr = texhr = 0;
}

static int load_dcomp(void) {
    if (!dcompdll) dcompdll = LoadLibraryA("dcomp.dll");
    if (!dcompdll) return 0;
#define DP(v, n) if (!v) v = (void *)GetProcAddress(dcompdll, n)
    DP(create1, "DCompositionCreateDevice");
    DP(create2, "DCompositionCreateDevice2");
    DP(create3, "DCompositionCreateDevice3");
    DP(createhandle, "DCompositionCreateSurfaceHandle");
    DP(getframeid, "DCompositionGetFrameId");
    DP(getstats, "DCompositionGetStatistics");
    DP(gettargetstats, "DCompositionGetTargetStatistics");
    DP(waitclock, "DCompositionWaitForCompositorClock");
    DP(attachdrag, "DCompositionAttachMouseDragToHwnd");
    DP(attachwheel, "DCompositionAttachMouseWheelToHwnd");
    DP(boostclock, "DCompositionBoostCompositorClock");
#undef DP
    return 1;
}

static HRESULT rendering_device(void) {
    if (d3d) return S_OK;
    if (d3dhr) return d3dhr;
    static HRESULT (WINAPI *create)(void *, D3D_DRIVER_TYPE, HMODULE, UINT, const D3D_FEATURE_LEVEL *, UINT, UINT, ID3D11Device **, D3D_FEATURE_LEVEL *, void **);
    if (!create) {
        HMODULE m = LoadLibraryA("d3d11.dll");
        if (m) create = (void *)GetProcAddress(m, "D3D11CreateDevice");
    }
    if (!create) return d3dhr = E_FAIL;
    D3D_FEATURE_LEVEL fl = D3D_FEATURE_LEVEL_11_0;
    d3dhr = create(NULL, D3D_DRIVER_TYPE_WARP, NULL, D3D11_CREATE_DEVICE_BGRA_SUPPORT, &fl, 1, D3D11_SDK_VERSION, &d3d, NULL, NULL);
    return d3dhr;
}

static HRESULT rendering_texture(void) {
    if (d3dtex) return S_OK;
    if (texhr) return texhr;
    HRESULT hr = rendering_device();
    if (FAILED(hr)) return texhr = hr;
    D3D11_TEXTURE2D_DESC d;
    memset(&d, 0, sizeof d);
    d.Width = d.Height = 64;
    d.MipLevels = d.ArraySize = 1;
    d.Format = DXGI_FORMAT_B8G8R8A8_UNORM;
    d.SampleDesc.Count = 1;
    d.Usage = D3D11_USAGE_DEFAULT;
    d.BindFlags = D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE;
    d.MiscFlags = D3D11_RESOURCE_MISC_SHARED | D3D11_RESOURCE_MISC_SHARED_NTHANDLE;
    texhr = ID3D11Device_CreateTexture2D(d3d, &d, NULL, &d3dtex);
    return texhr;
}

static const GUID IID_D3D11Fence = { 0xaffde9d1, 0x1df7, 0x4bb7, { 0x8a, 0x34, 0x0f, 0x46, 0x25, 0x1d, 0xab, 0x80 } };

static HRESULT create_dcomp_device(int version, int use_render, const GUID *iid, void **out) {
    if (!load_dcomp()) return E_FAIL;
    void *render = NULL, *dxgi = NULL;
    HRESULT hr = S_OK;
    if (use_render) {
        hr = rendering_device();
        if (FAILED(hr)) return hr;
        render = d3d;
        if (version == 1) {
            hr = qi(d3d, &IID_IDXGIDevice, &dxgi);
            if (FAILED(hr)) return hr;
            render = dxgi;
        }
    }
    if (version == 1 && create1) hr = create1(render, iid, out);
    else if (version == 2 && create2) hr = create2(render, iid, out);
    else if (version == 3 && create3) hr = create3(render, iid, out);
    else hr = E_FAIL;
    if (dxgi) comrelease(dxgi);
    return hr;
}

static const struct dcmp_ifc *find_ifc(const char *name) {
    for (int i = 0; i < (int)(sizeof ifcs / sizeof *ifcs); i++)
        if (!strcmp(ifcs[i].name, name)) return &ifcs[i];
    return NULL;
}
static HRESULT qi_named(void *o, const char *name, void **out) {
    const struct dcmp_ifc *i = find_ifc(name);
    if (!i) return E_FAIL;
    return qi(o, i->iid, out);
}

/* every interface made for a call is owned here until the line ends, deepest object first */
static void *make_interface(const char *name, HRESULT *phr);
static void *need_interface(const char *name, HRESULT *phr, int *setup) {
    void *o = make_interface(name, phr);
    if (!o) *setup = 1;
    return o;
}

static void *make_device_interface(const char *name, HRESULT *phr) {
    void *out = NULL;
    HRESULT hr;
    for (int i = 0; i < ndevcache; i++)
        if (!strcmp(devcachenames[i], name)) { *phr = S_OK; return devcacheobjs[i]; }
    if (!rootdev) {
        hr = create_dcomp_device(3, 1, &IID_CompositionDevice, &rootdev);
        if (FAILED(hr) || !rootdev) { *phr = FAILED(hr) ? hr : E_FAIL; return NULL; }
        own(rootdev);
    }
    if (!strcmp(name, "IDCompositionDevice")) { *phr = S_OK; return rootdev; }
    hr = qi_named(rootdev, name, &out);
    if (FAILED(hr) || !out) { *phr = FAILED(hr) ? hr : E_FAIL; return NULL; }
    own(out);
    if (ndevcache < 16) {
        devcachenames[ndevcache] = name;
        devcacheobjs[ndevcache] = out;
        ndevcache++;
    }
    *phr = S_OK;
    return out;
}

static void *make_visual_family(const char *name, HRESULT *phr) {
    void *dev = make_interface("IDCompositionDevice2", phr);
    if (!dev) return NULL;
    void *v = NULL, *out = NULL;
    HRESULT hr = callP(dev, 6, &v);
    if (FAILED(hr) || !v) { *phr = FAILED(hr) ? hr : E_FAIL; return NULL; }
    own(v);
    if (!strcmp(name, "IDCompositionVisual")) { *phr = S_OK; return v; }
    hr = qi_named(v, name, &out);
    if (FAILED(hr) || !out) { *phr = FAILED(hr) ? hr : E_FAIL; return NULL; }
    own(out);
    *phr = S_OK;
    return out;
}

static void *make_interface(const char *name, HRESULT *phr) {
    const struct dcmp_ifc *ii = find_ifc(name);
    if (!ii) { *phr = E_FAIL; return NULL; }
    if (!strncmp(name, "IDCompositionDevice", 19) || !strcmp(name, "IDCompositionDesktopDevice") || !strcmp(name, "IDCompositionInkTrailDevice"))
        return make_device_interface(name, phr);
    if (!strncmp(name, "IDCompositionVisual", 19)) return make_visual_family(name, phr);
    void *out = NULL;
    HRESULT hr = E_FAIL;
    if (!strcmp(name, "IDCompositionTarget")) {
        void *dev = make_interface("IDCompositionDesktopDevice", phr);
        if (!dev) return NULL;
        hr = callPXP(dev, 24, kz_window(), FALSE, &out);
    } else if (!strcmp(name, "IDCompositionAnimation")) {
        void *dev = make_interface("IDCompositionDevice2", phr); if (!dev) return NULL;
        hr = callP(dev, 23, &out);
    } else if (!strcmp(name, "IDCompositionEffectGroup")) {
        void *dev = make_interface("IDCompositionDevice2", phr); if (!dev) return NULL;
        hr = callP(dev, 21, &out);
    } else if (!strcmp(name, "IDCompositionRectangleClip")) {
        void *dev = make_interface("IDCompositionDevice2", phr); if (!dev) return NULL;
        hr = callP(dev, 22, &out);
    } else if (!strcmp(name, "IDCompositionSurface") || !strcmp(name, "IDCompositionVirtualSurface")) {
        void *dev = make_interface("IDCompositionDevice2", phr); if (!dev) return NULL;
        hr = callXXXXP(dev, !strcmp(name, "IDCompositionSurface") ? 8 : 9, 64, 64, DXGI_FORMAT_B8G8R8A8_UNORM, 1, &out);
    } else if (!strcmp(name, "IDCompositionSurfaceFactory")) {
        void *dev = make_interface("IDCompositionDevice2", phr); if (!dev) return NULL;
        hr = rendering_device();
        if (SUCCEEDED(hr)) hr = callPP(dev, 7, d3d, &out);
    } else if (!strcmp(name, "IDCompositionTexture")) {
        void *dev = make_interface("IDCompositionDevice4", phr); if (!dev) return NULL;
        hr = rendering_texture();
        if (SUCCEEDED(hr)) hr = callPP(dev, 38, d3dtex, &out);
    } else if (!strcmp(name, "IDCompositionDynamicTexture")) {
        void *dev = make_interface("IDCompositionDevice5", phr); if (!dev) return NULL;
        hr = callP(dev, 39, &out);
    } else if (!strcmp(name, "IDCompositionDelegatedInkTrail")) {
        void *dev = make_interface("IDCompositionInkTrailDevice", phr); if (!dev) return NULL;
        hr = callP(dev, 3, &out);
    } else {
        static const struct { const char *name; int slot; } simple[] = {
            { "IDCompositionTranslateTransform", 10 }, { "IDCompositionScaleTransform", 11 },
            { "IDCompositionRotateTransform", 12 }, { "IDCompositionSkewTransform", 13 },
            { "IDCompositionMatrixTransform", 14 }, { "IDCompositionTranslateTransform3D", 16 },
            { "IDCompositionScaleTransform3D", 17 }, { "IDCompositionRotateTransform3D", 18 },
            { "IDCompositionMatrixTransform3D", 19 },
        };
        static const struct { const char *name; int slot; } effects[] = {
            { "IDCompositionGaussianBlurEffect", 24 }, { "IDCompositionBrightnessEffect", 25 },
            { "IDCompositionColorMatrixEffect", 26 }, { "IDCompositionShadowEffect", 27 },
            { "IDCompositionHueRotationEffect", 28 }, { "IDCompositionSaturationEffect", 29 },
            { "IDCompositionTurbulenceEffect", 30 }, { "IDCompositionLinearTransferEffect", 31 },
            { "IDCompositionTableTransferEffect", 32 }, { "IDCompositionCompositeEffect", 33 },
            { "IDCompositionBlendEffect", 34 }, { "IDCompositionArithmeticCompositeEffect", 35 },
            { "IDCompositionAffineTransform2DEffect", 36 },
        };
        int slot = -1, effect = 0;
        for (int i = 0; i < 9; i++) if (!strcmp(name, simple[i].name)) slot = simple[i].slot;
        for (int i = 0; i < 13; i++) if (!strcmp(name, effects[i].name)) { slot = effects[i].slot; effect = 1; }
        if (!strcmp(name, "IDCompositionFilterEffect")) { slot = 24; effect = 2; }
        if (slot < 0) { *phr = E_FAIL; return NULL; }
        void *dev = make_interface(effect ? "IDCompositionDevice3" : "IDCompositionDevice2", phr);
        if (!dev) return NULL;
        void *made = NULL;
        hr = callP(dev, slot, &made);
        if (SUCCEEDED(hr) && made) {
            if (effect != 2) out = made;
            else {
                own(made);
                hr = qi_named(made, name, &out);
                if (FAILED(hr)) out = NULL;
            }
        }
    }
    if (FAILED(hr) || !out) { *phr = FAILED(hr) ? hr : E_FAIL; return NULL; }
    own(out);
    *phr = S_OK;
    return out;
}

/* ------------------------------ canonical method inputs ------------------------------ */

static float m32[6] = { 1, 0, 0, 1, 0, 0 };
static float m4x4[16] = { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 };
static float m5x4[20] = { 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0 };
static float v2[2] = { 0.5f, 0.5f };
static float v4[4] = { 0.5f, 0.5f, 0.5f, 0.5f };
static float table2[2] = { 0, 1 };
static float color4[4] = { 1, 0.5f, 0.25f, 1 };
static float inkpoint[3] = { 8, 8, 2 };
static RECT rect64 = { 0, 0, 64, 64 };
static unsigned urect64[4] = { 0, 0, 64, 64 };
static long lrect64[4] = { 0, 0, 64, 64 };
static float rectf[4] = { 0, 0, 64, 64 };

static HRESULT surface_begin(void *surface, void **update) {
    POINT pt = { 0, 0 };
    *update = NULL;
    return callPPPP(surface, 3, NULL, (void *)&IID_IDXGISurface1, update, &pt);
}

static HRESULT composition_surface_handle(HANDLE *h) {
    if (!load_dcomp() || !createhandle) return E_FAIL;
    if (!surfacehandle) {
        HRESULT hr = createhandle(3, NULL, &surfacehandle);
        if (FAILED(hr)) return hr;
    }
    *h = surfacehandle;
    return S_OK;
}

static UINT enum_value(const char *name) {
    if (!strcmp(name, "SetNumOctaves") || !strcmp(name, "SetSeed")) return 1;
    if (!strcmp(name, "SetAlphaMode")) return 1;
    if (!strcmp(name, "SetVisible") || !strncmp(name, "SetRedDisable", 13) || !strncmp(name, "SetGreenDisable", 15) ||
        !strncmp(name, "SetBlueDisable", 14) || !strncmp(name, "SetAlphaDisable", 15) ||
        !strcmp(name, "SetClampOutput") || !strcmp(name, "SetStitchable")) return 1;
    return 0;
}

static HRESULT invoke_method(const struct dcmp_method *m, const char *ifc, const char *name, void *obj, int *setup) {
    void *made = NULL;
    HRESULT hr = E_FAIL;
#define NEED(n, v) void *v = NULL; { HRESULT h2 = S_OK; v = need_interface((n), &h2, setup); if (!v) return h2; }
    /* factories: output-object methods first, then the ones with inputs */
    if (!strncmp(name, "Create", 6) && m->sig == SIG_P) {
        hr = callP(obj, m->slot, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateSurface") || !strcmp(name, "CreateVirtualSurface")) {
        hr = callXXXXP(obj, m->slot, 64, 64, DXGI_FORMAT_B8G8R8A8_UNORM, 1, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateTargetForHwnd")) {
        hr = callPXP(obj, m->slot, kz_window(), FALSE, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateSurfaceFromHwnd")) {
        hr = callPP(obj, m->slot, kz_window(), &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateSurfaceFromHandle")) {
        HANDLE h = NULL;
        hr = composition_surface_handle(&h);
        if (FAILED(hr)) { *setup = 1; return hr; }
        hr = callPP(obj, m->slot, h, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateTransformGroup") || !strcmp(name, "CreateTransform3DGroup")) {
        const char *tn = !strcmp(name, "CreateTransformGroup") ? "IDCompositionTranslateTransform" : "IDCompositionTranslateTransform3D";
        NEED(tn, child);
        NEED(tn, child2);
        void *children[2] = { child, child2 };
        hr = callPXP(obj, m->slot, children, 2, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateSurfaceFactory")) {
        hr = rendering_device();
        if (FAILED(hr)) { *setup = 1; return hr; }
        hr = callPP(obj, m->slot, d3d, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateCompositionTexture")) {
        hr = rendering_texture();
        if (FAILED(hr)) { *setup = 1; return hr; }
        hr = callPP(obj, m->slot, d3dtex, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }
    if (!strcmp(name, "CreateDelegatedInkTrailForSwapChain")) {
        hr = callPP(obj, m->slot, NULL, &made);
        if (SUCCEEDED(hr) && made) own(made);
        return hr;
    }

    /* device queries */
    if (!strcmp(name, "CheckDeviceState")) { BOOL b = 0; return callP(obj, m->slot, &b); }
    if (!strcmp(name, "GetFrameStatistics")) { UINT64 stats[8] = { 0 }; return callP(obj, m->slot, stats); }
    if (!strcmp(name, "CheckCompositionTextureSupport")) {
        BOOL b = 0;
        hr = rendering_device();
        if (FAILED(hr)) { *setup = 1; return hr; }
        return callPP(obj, m->slot, d3d, &b);
    }

    /* animation overloads (the first overload of each animation/scalar pair) */
    if (m->anim) {
        NEED("IDCompositionAnimation", animation);
        hr = callDFFFF(animation, 6, 0.0, 0.25f, 1.0f, 0.0f, 0.5f);
        if (SUCCEEDED(hr)) hr = callDF(animation, 8, 1.0, 0.5f);
        if (FAILED(hr)) { *setup = 1; return hr; }
        if (strstr(name, "TableValue")) {
            int channel = strstr(name, "Green") ? 5 : strstr(name, "Blue") ? 6 : strstr(name, "Alpha") ? 7 : 4;
            hr = callPX(obj, channel, table2, 2);
            if (FAILED(hr)) { *setup = 1; return hr; }
        }
        if (m->sig == SIG_P) return callP(obj, m->slot, animation);
        if (m->sig == SIG_XP) return callXP(obj, m->slot, 0, animation);
        if (m->sig == SIG_XXP) return callXXP(obj, m->slot, 0, 0, animation);
    }

    /* visual tree and visual state */
    if (!strcmp(name, "SetRoot")) { NEED("IDCompositionVisual", v); return callP(obj, m->slot, v); }
    if (!strcmp(name, "SetContent")) { NEED("IDCompositionSurface", v); return callP(obj, m->slot, v); }
    if (!strcmp(name, "SetTransform")) {
        if (!strcmp(ifc, "IDCompositionVisual3")) {
            if (m->variant == 0) { NEED("IDCompositionTranslateTransform3D", v); return callP(obj, m->slot, v); }
            return callP(obj, m->slot, m4x4);
        }
        if (m->variant == 0) { NEED("IDCompositionTranslateTransform", v); return callP(obj, m->slot, v); }
        return callP(obj, m->slot, m32);
    }
    if (!strcmp(name, "SetTransformParent")) { NEED("IDCompositionVisual", v); return callP(obj, m->slot, v); }
    if (!strcmp(name, "SetTransform3D")) { NEED("IDCompositionTranslateTransform3D", v); return callP(obj, m->slot, v); }
    if (!strcmp(name, "SetEffect")) { NEED("IDCompositionEffectGroup", v); return callP(obj, m->slot, v); }
    if (!strcmp(name, "SetClip")) {
        if (m->variant == 0) { NEED("IDCompositionRectangleClip", v); return callP(obj, m->slot, v); }
        return callP(obj, m->slot, rectf);
    }
    if (!strcmp(name, "AddVisual")) {
        NEED("IDCompositionVisual", child);
        return callPXP(obj, m->slot, child, FALSE, NULL);
    }
    if (!strcmp(name, "RemoveVisual")) {
        NEED("IDCompositionVisual", child);
        hr = callPXP(obj, 16, child, FALSE, NULL);
        if (FAILED(hr)) { *setup = 1; return hr; }
        return callP(obj, m->slot, child);
    }
    if (!strcmp(name, "RemoveAllVisuals")) {
        NEED("IDCompositionVisual", child);
        hr = callPXP(obj, 16, child, FALSE, NULL);
        if (FAILED(hr)) { *setup = 1; return hr; }
        return call0(obj, m->slot);
    }
    if (!strcmp(name, "EnableHeatMap")) return callP(obj, m->slot, color4);

    /* surfaces */
    if (!strcmp(name, "BeginDraw")) {
        void *update = NULL;
        hr = surface_begin(obj, &update);
        if (update) comrelease(update);
        if (SUCCEEDED(hr)) call0(obj, 4);
        return hr;
    }
    if (!strcmp(name, "EndDraw")) {
        void *update = NULL;
        hr = surface_begin(obj, &update);
        if (update) comrelease(update);
        if (FAILED(hr)) { *setup = 1; return hr; }
        return call0(obj, m->slot);
    }
    if (!strcmp(name, "SuspendDraw")) {
        void *update = NULL;
        hr = surface_begin(obj, &update);
        if (update) comrelease(update);
        if (FAILED(hr)) { *setup = 1; return hr; }
        hr = call0(obj, m->slot);
        if (SUCCEEDED(hr)) { call0(obj, 6); call0(obj, 4); }
        return hr;
    }
    if (!strcmp(name, "ResumeDraw")) {
        void *update = NULL;
        hr = surface_begin(obj, &update);
        if (update) comrelease(update);
        if (FAILED(hr)) { *setup = 1; return hr; }
        hr = call0(obj, 5);
        if (FAILED(hr)) { *setup = 1; call0(obj, 4); return hr; }
        hr = call0(obj, m->slot);
        call0(obj, 4);
        return hr;
    }
    if (!strcmp(name, "Scroll")) {
        void *update = NULL;
        hr = surface_begin(obj, &update);
        if (update) comrelease(update);
        if (FAILED(hr)) { *setup = 1; return hr; }
        hr = call0(obj, 4);
        if (FAILED(hr)) { *setup = 1; return hr; }
        RECT clip = rect64;
        return callPPXX(obj, m->slot, &rect64, &clip, 1, 1);
    }
    if (!strcmp(name, "Resize")) return callXX(obj, m->slot, 64, 64);
    if (!strcmp(name, "Trim")) { RECT rects[1] = { rect64 }; return callPX(obj, m->slot, rects, 1); }

    /* matrices, vectors and input data */
    if (!strcmp(name, "SetTransformMatrix")) return callP(obj, m->slot, m32);
    if (!strcmp(name, "SetMatrix")) {
        if (!strcmp(ifc, "IDCompositionMatrixTransform3D")) return callP(obj, m->slot, m4x4);
        if (!strcmp(ifc, "IDCompositionColorMatrixEffect")) return callP(obj, m->slot, m5x4);
        return callP(obj, m->slot, m32);
    }
    if (!strcmp(name, "SetWhitePoint") || !strcmp(name, "SetBlackPoint") || !strcmp(name, "SetOffset") || !strcmp(name, "SetBaseFrequency") || !strcmp(name, "SetSize")) return callP(obj, m->slot, v2);
    if (!strcmp(name, "SetColor") || !strcmp(name, "SetCoefficients")) return callP(obj, m->slot, v4);
    if (!strcmp(name, "SetRedTable") || !strcmp(name, "SetGreenTable") || !strcmp(name, "SetBlueTable") || !strcmp(name, "SetAlphaTable")) return callPX(obj, m->slot, table2, 2);
    if (strstr(name, "TableValue")) {
        int channel = strstr(name, "Green") ? 5 : strstr(name, "Blue") ? 6 : strstr(name, "Alpha") ? 7 : 4;
        hr = callPX(obj, channel, table2, 2);
        if (FAILED(hr)) { *setup = 1; return hr; }
    }
    if (!strcmp(name, "SetInput")) return callXPX(obj, m->slot, 0, NULL, 0);

    /* delegated ink trails */
    if (!strcmp(name, "AddTrailPoints")) { UINT generation = 0; return callPXP(obj, m->slot, inkpoint, 1, &generation); }
    if (!strcmp(name, "AddTrailPointsWithPrediction")) { UINT generation = 0; return callPXPXP(obj, m->slot, inkpoint, 1, inkpoint, 1, &generation); }
    if (!strcmp(name, "RemoveTrailPoints")) {
        UINT generation = 0;
        hr = callPXP(obj, 3, inkpoint, 1, &generation);
        if (FAILED(hr)) { *setup = 1; return hr; }
        return callX(obj, m->slot, generation);
    }
    if (!strcmp(name, "StartNewTrail")) return callP(obj, m->slot, color4);

    /* composition textures */
    if (!strcmp(name, "SetSourceRect")) return callP(obj, m->slot, urect64);
    if (!strcmp(name, "GetAvailableFence")) {
        UINT64 value = 0;
        void *fence = NULL;
        hr = callPPP(obj, m->slot, &value, (void *)&IID_D3D11Fence, &fence);
        if (fence) comrelease(fence);
        return hr;
    }
    if (!strcmp(name, "SetTexture")) {
        NEED("IDCompositionTexture", texture);
        if (m->variant == 0) return callPPZ(obj, m->slot, texture, lrect64, 1);
        return callP(obj, m->slot, texture);
    }

    if (!strcmp(name, "AddRepeat")) {
        hr = callDFFFF(obj, 6, 0.0, 1.0f, 1.0f, 0.0f, 0.0f);
        if (FAILED(hr)) { *setup = 1; return hr; }
        return callDD(obj, m->slot, 0.0, 1.0);
    }

    /* the scalar, boolean, enumeration, time and segment inputs share one benign value domain */
    switch (m->sig) {
    case SIG_0: return call0(obj, m->slot);
    case SIG_F: return callF(obj, m->slot, 0.5f);
    case SIG_X: return callX(obj, m->slot, enum_value(name));
    case SIG_Q: return callQ(obj, m->slot, 0);
    case SIG_DD: return callDD(obj, m->slot, 0.0, 1.0);
    case SIG_DF: return callDF(obj, m->slot, 1.0, 0.5f);
    case SIG_DFFFF: return callDFFFF(obj, m->slot, 0.0, 0.5f, 0.5f, 0.5f, 0.5f);
    case SIG_XF: return callXF(obj, m->slot, 0, 0.5f);
    case SIG_XXF: return callXXF(obj, m->slot, 0, 0, 0.5f);
    default: return E_NOTIMPL;
    }
#undef NEED
}

static const struct dcmp_method *find_method(const char *api, int variant) {
    for (int i = 0; i < (int)(sizeof methods / sizeof *methods); i++)
        if (methods[i].variant == variant && !strcmp(methods[i].api, api)) return &methods[i];
    return NULL;
}
static void split_api(const char *api, char *ifc, char *name) {
    const char *u = strchr(api, '_');
    size_t n = u ? (size_t)(u - api) : strlen(api);
    memcpy(ifc, api, n);
    ifc[n] = 0;
    strcpy(name, u ? u + 1 : "");
}

/* dcall <Interface_Method> <overload-index>: one canonical invocation of that metadata method */
static void op_dcall(void) {
    if (ntok != 3) { bad = 1; return; }
    int variant = (int)num(2);
    if (bad) return;
    const struct dcmp_method *m = find_method(tok[1], variant);
    if (!m) { bad = 1; return; }
    if (!load_dcomp()) { out("dcall %s %d none\n", m->api, variant); return; }
    char ifc[96], name[96];
    split_api(m->api, ifc, name);
    HRESULT hr = S_OK;
    int setup = 0;
    void *obj = make_interface(ifc, &hr);
    if (obj) hr = invoke_method(m, ifc, name, obj, &setup);
    else setup = 1;
    out("dcall %s %d %s hr %08lx\n", m->api, variant, setup ? "setup" : "call", hr);
    release_owned();
}

/* dcdev <1|2|3> <null|d3d>: DCompositionCreateDevice*, then the device interfaces it QueryInterfaces to */
static void op_dcdev(void) {
    if (ntok != 3) { bad = 1; return; }
    int version = (int)num(1), d3dflag = is(2, "d3d");
    if (bad || version < 1 || version > 3 || !(d3dflag || is(2, "null"))) { bad = 1; return; }
    if (!load_dcomp()) { out("dcdev %d %s none\n", version, tok[2]); return; }
    const GUID *iid = &IID_CompositionDevice;
    void *dev = NULL;
    HRESULT hr = create_dcomp_device(version, d3dflag, iid, &dev);
    unsigned mask = 0;
    if (SUCCEEDED(hr) && dev) {
        static const char *want[] = {
            "IDCompositionDevice", "IDCompositionDevice2", "IDCompositionDesktopDevice", "IDCompositionDevice3",
            "IDCompositionDevice4", "IDCompositionDevice5", "IDCompositionInkTrailDevice", "IDCompositionDeviceDebug",
        };
        for (int i = 0; i < 8; i++) {
            void *q = NULL;
            if (SUCCEEDED(qi_named(dev, want[i], &q)) && q) { mask |= 1u << i; comrelease(q); }
        }
        comrelease(dev);
    }
    out("dcdev %d %s hr %08lx qi %02x\n", version, tok[2], hr, mask);
}

/* dcfn <DCompositionFunction>: one canonical invocation of a compositor utility function */
static void op_dcfn(void) {
    if (ntok != 2) { bad = 1; return; }
    const char *n = tok[1];
    if (!load_dcomp()) { out("dcfn %s none\n", n); return; }
    HRESULT hr = E_FAIL;
    int known = 1;
    if (!strcmp(n, "DCompositionBoostCompositorClock")) hr = boostclock ? boostclock(TRUE) : E_FAIL;
    else if (!strcmp(n, "DCompositionAttachMouseDragToHwnd") || !strcmp(n, "DCompositionAttachMouseWheelToHwnd")) {
        int setup = 0;
        void *v = need_interface("IDCompositionVisual", &hr, &setup);
        HRESULT (WINAPI *attach)(void *, HWND, BOOL) = !strcmp(n, "DCompositionAttachMouseDragToHwnd") ? attachdrag : attachwheel;
        if (v) hr = attach ? attach(v, kz_window(), TRUE) : E_FAIL;
        release_owned();
    } else if (!strcmp(n, "DCompositionCreateSurfaceHandle")) {
        HANDLE h = NULL;
        hr = createhandle ? createhandle(3, NULL, &h) : E_FAIL;
        if (SUCCEEDED(hr) && h) CloseHandle(h);
    } else if (!strcmp(n, "DCompositionGetFrameId")) {
        UINT64 id = 0;
        hr = getframeid ? getframeid(COMPOSITION_FRAME_ID_COMPLETED, &id) : E_FAIL;
    } else if (!strcmp(n, "DCompositionGetStatistics")) {
        UINT64 id = 0, stats[3] = { 0 };
        UINT actual = 0;
        hr = getframeid ? getframeid(COMPOSITION_FRAME_ID_COMPLETED, &id) : E_FAIL;
        if (SUCCEEDED(hr)) hr = getstats ? getstats(id, stats, 0, NULL, &actual) : E_FAIL;
    } else if (!strcmp(n, "DCompositionGetTargetStatistics")) {
        UINT64 id = 0, targetid[4] = { 0 }, stats[12] = { 0 };
        hr = getframeid ? getframeid(COMPOSITION_FRAME_ID_COMPLETED, &id) : E_FAIL;
        if (SUCCEEDED(hr)) hr = gettargetstats ? gettargetstats(id, targetid, stats) : E_FAIL;
    } else if (!strcmp(n, "DCompositionWaitForCompositorClock")) {
        HANDLE event = CreateEventW(NULL, TRUE, FALSE, NULL);
        HANDLE handles[1] = { event };
        UINT r = waitclock && event ? waitclock(1, handles, 0) : (UINT)-1;
        if (event) CloseHandle(event);
        out("dcfn %s ret %08lx\n", n, r);
        return;
    } else known = 0;
    if (!known) { bad = 1; return; }
    out("dcfn %s hr %08lx\n", n, hr);
}

static const struct kz_op dcomp_ops[] = {
    { "dcall", op_dcall },
    { "dcdev", op_dcdev },
    { "dcfn", op_dcfn },
    { 0 },
};
const struct kz_api dcomp_api = { "dcomp", dcomp_ops, dcomp_reset };
