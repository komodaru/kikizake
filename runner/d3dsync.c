#include "core.h"
#define WIDL_C_INLINE_WRAPPERS
#include <d3d11_1.h>
#include <dxgi1_4.h>
/* Direct3D 11 with DXGI (SPEC.md "Direct3D 11 and DXGI"): what a device shares with others and
 * with the screen, and the order its work lands in. Maps, deferred contexts and their command
 * lists, shared resources (a second device, keyed mutexes), GDI device contexts of surfaces, the
 * rasterizer's forced sample count, swap chains made on the Direct3D 11 device (the bit-block
 * transfer and the flip models, Present, Present1, the present count and frame statistics), and
 * the display modes of the first output. The lines act on runner/d3dres.c's resource slots and
 * the device of runner/d3d11.c's device11. */

extern ID3D11Device *dev11;
IUnknown *kz_res11(int s);
int kz_resdim(int s);
void kz_res11_put(int s, IUnknown *o, int dim);
ID3D11DeviceContext *kz_ctx11(void);

#define SLOTS 16
#define LISTS 4
ID3D11DeviceContext *kz_deferred;
static ID3D11CommandList *lists[LISTS];
static ID3D11Device *dev11b;
static HANDLE shared[SLOTS];
static int sharednt[SLOTS];
static HDC heldc;
static IDXGISwapChain1 *chain;
static IDXGIOutput *output;

void kz_d3dsync_reset(void) {
    if (chain) {
        IDXGISwapChain1_SetFullscreenState(chain, FALSE, NULL);
        IDXGISwapChain1_Release(chain);
        chain = NULL;
    }
    if (output) { IDXGIOutput_Release(output); output = NULL; }
    heldc = NULL;
    for (int i = 0; i < SLOTS; i++) {
        if (shared[i] && sharednt[i]) CloseHandle(shared[i]);
        shared[i] = NULL;
        sharednt[i] = 0;
    }
    for (int i = 0; i < LISTS; i++)
        if (lists[i]) { ID3D11CommandList_Release(lists[i]); lists[i] = NULL; }
    if (kz_deferred) { ID3D11DeviceContext_Release(kz_deferred); kz_deferred = NULL; }
    if (dev11b) { ID3D11Device_Release(dev11b); dev11b = NULL; }
}

static int nodev11(void) {
    if (dev11) return 0;
    out("nodev\n");
    return 1;
}

static int slot(int i, int max) {
    long s = num(i);
    if (s < 0 || s >= max) bad = 1;
    return bad ? 0 : (int)s;
}

static ID3D11DeviceContext *immediate(ID3D11Device *d) {
    ID3D11DeviceContext *c;
    ID3D11Device_GetImmediateContext(d, &c);
    ID3D11DeviceContext_Release(c); /* (the device keeps it) */
    return c;
}

static unsigned xorshift(unsigned *x) {
    *x ^= *x << 13; *x ^= *x >> 17; *x ^= *x << 5;
    return *x;
}

/* map <res> <sub> <type> <flags> <seed> <offset> <bytes>: Map on the case's context (the deferred
 * one between "deferred begin" and "deferred finish"); a map that may write writes <bytes> bytes
 * of xorshift32 (seed, 0: 0x9e3779b9) from byte <offset> of the mapping, a map that may read
 * prints the <bytes> bytes there first; Unmap. "map hr <hr>" when Map fails, else "map ok" and
 * for READ / READ_WRITE "map <hex>" */
static void op_map(void) {
    int r = slot(1, SLOTS);
    UINT sub = (UINT)num(2), type = (UINT)num(3), flags = (UINT)num(4), seed = (UINT)num(5), at = (UINT)num(6), n = (UINT)num(7);
    if (ntok != 8 || n > 4096 || at > 65536) bad = 1;
    if (bad || nodev11()) return;
    IUnknown *o = kz_res11(r);
    if (!o) { out("map nores\n"); return; }
    ID3D11DeviceContext *c = kz_ctx11();
    D3D11_MAPPED_SUBRESOURCE m;
    memset(&m, 0, sizeof m);
    HRESULT hr = ID3D11DeviceContext_Map(c, (ID3D11Resource *)o, sub, type, flags, &m);
    if (FAILED(hr)) { out("map hr %08lx\n", hr); return; }
    /* (a WAS_STILL_DRAWING answer is a success code Map gives with DO_NOT_WAIT) */
    if (hr != S_OK) { out("map hr %08lx\n", hr); return; }
    unsigned char *p = (unsigned char *)m.pData + at;
    if (type == D3D11_MAP_READ || type == D3D11_MAP_READ_WRITE) { out("map "); out_hex(p, (int)n); }
    else out("map ok\n");
    if (type != D3D11_MAP_READ) {
        unsigned x = seed ? seed : 0x9e3779b9u;
        for (UINT i = 0; i < n; i++) p[i] = (unsigned char)xorshift(&x);
    }
    ID3D11DeviceContext_Unmap(c, (ID3D11Resource *)o, sub);
}

/* deferred begin: CreateDeferredContext(0); until "deferred finish" the device11 lines go to it
 * ("deferred hr <hr>" when it is refused)
 * deferred finish <list> <restore>: FinishCommandList into the list slot, then the immediate
 *   context again: "deferred hr <hr>" when it fails
 * deferred exec <list> <restore>: ExecuteCommandList of that list on the immediate context
 * deferred threading: CheckFeatureSupport(THREADING): "threading <concurrent creates> <lists>" */
static void op_deferred(void) {
    if (nodev11()) return;
    if (is(1, "begin")) {
        if (ntok != 2) { bad = 1; return; }
        if (kz_deferred) { ID3D11DeviceContext_Release(kz_deferred); kz_deferred = NULL; }
        ID3D11DeviceContext *d = NULL;
        HRESULT hr = ID3D11Device_CreateDeferredContext(dev11, 0, &d);
        if (FAILED(hr)) { out("deferred hr %08lx\n", hr); return; }
        kz_deferred = d;
    } else if (is(1, "finish") || is(1, "exec")) {
        int l = slot(2, LISTS);
        BOOL restore = (BOOL)num(3);
        if (ntok != 4 || bad) { bad = 1; return; }
        if (is(1, "finish")) {
            if (!kz_deferred) { out("deferred none\n"); return; }
            if (lists[l]) { ID3D11CommandList_Release(lists[l]); lists[l] = NULL; }
            HRESULT hr = ID3D11DeviceContext_FinishCommandList(kz_deferred, restore, &lists[l]);
            if (FAILED(hr)) { lists[l] = NULL; out("deferred hr %08lx\n", hr); }
            ID3D11DeviceContext_Release(kz_deferred);
            kz_deferred = NULL;
        } else {
            if (!lists[l]) { out("deferred nolist\n"); return; }
            ID3D11DeviceContext_ExecuteCommandList(immediate(dev11), lists[l], restore);
        }
    } else if (is(1, "threading")) {
        if (ntok != 2) { bad = 1; return; }
        D3D11_FEATURE_DATA_THREADING t = { 0xcccccccc, 0xcccccccc };
        HRESULT hr = ID3D11Device_CheckFeatureSupport(dev11, D3D11_FEATURE_THREADING, &t, sizeof t);
        if (FAILED(hr)) out("threading hr %08lx\n", hr);
        else out("threading %x %x\n", t.DriverConcurrentCreates, t.DriverCommandLists);
    } else bad = 1;
}

/* device11b: a second Direct3D 11 device (feature level 11_0, hardware, else WARP) for "open
 * <dst> <src> <kmt|nt> b" */
static void op_device11b(void) {
    if (ntok != 1) { bad = 1; return; }
    if (nodev11()) return;
    static HRESULT (WINAPI *create)(void *, D3D_DRIVER_TYPE, HMODULE, UINT, const D3D_FEATURE_LEVEL *, UINT, UINT, ID3D11Device **, D3D_FEATURE_LEVEL *, void **);
    if (!create) create = (void *)GetProcAddress(GetModuleHandleA("d3d11.dll"), "D3D11CreateDevice");
    if (dev11b) { ID3D11Device_Release(dev11b); dev11b = NULL; }
    D3D_FEATURE_LEVEL fl = D3D_FEATURE_LEVEL_11_0;
    HRESULT hr = create(NULL, D3D_DRIVER_TYPE_HARDWARE, NULL, 0, &fl, 1, D3D11_SDK_VERSION, &dev11b, NULL, NULL);
    if (FAILED(hr)) hr = create(NULL, D3D_DRIVER_TYPE_WARP, NULL, 0, &fl, 1, D3D11_SDK_VERSION, &dev11b, NULL, NULL);
    if (FAILED(hr)) { dev11b = NULL; out("device11b failed %08lx\n", hr); return; }
    out("device11b ok\n");
}

/* share <res> kmt: IDXGIResource::GetSharedHandle; share <res> nt <access>:
 * IDXGIResource1::CreateSharedHandle(NULL, access, NULL). The handle stays with the slot:
 * "share ok", "share null" (a NULL handle) or "share hr <hr>" */
static void op_share(void) {
    int r = slot(1, SLOTS), nt = is(2, "nt");
    if (!(nt || is(2, "kmt")) || ntok != 3 + nt) bad = 1;
    DWORD access = nt ? (DWORD)num(3) : 0;
    if (bad || nodev11()) return;
    IUnknown *o = kz_res11(r);
    if (!o) { out("share nores\n"); return; }
    if (shared[r] && sharednt[r]) CloseHandle(shared[r]);
    shared[r] = NULL;
    HANDLE h = NULL;
    HRESULT hr;
    if (nt) {
        IDXGIResource1 *d = NULL;
        hr = IUnknown_QueryInterface(o, &IID_IDXGIResource1, (void **)&d);
        if (SUCCEEDED(hr)) { hr = IDXGIResource1_CreateSharedHandle(d, NULL, access, NULL, &h); IDXGIResource1_Release(d); }
    } else {
        IDXGIResource *d = NULL;
        hr = IUnknown_QueryInterface(o, &IID_IDXGIResource, (void **)&d);
        if (SUCCEEDED(hr)) { hr = IDXGIResource_GetSharedHandle(d, &h); IDXGIResource_Release(d); }
    }
    if (FAILED(hr)) { out("share hr %08lx\n", hr); return; }
    shared[r] = h;
    sharednt[r] = nt;
    out(h ? "share ok\n" : "share null\n");
}

/* open <dst> <src> kmt|nt a|b: the src slot's shared handle opened as the src's kind (texture 2D
 * or buffer) on the case's device (a) or the second one (b): OpenSharedResource (kmt) or
 * ID3D11Device1::OpenSharedResource1 (nt), into the dst slot: "open =" and the description's
 * words (as tex / buf print them), or "open hr <hr>" */
static void op_open(void) {
    int d = slot(1, SLOTS), s = slot(2, SLOTS), nt = is(3, "nt"), b = is(4, "b");
    if (!(nt || is(3, "kmt")) || !(b || is(4, "a")) || ntok != 5) bad = 1;
    if (bad || nodev11()) return;
    ID3D11Device *dv = b ? dev11b : dev11;
    if (!dv) { out("open nodev\n"); return; }
    if (!kz_res11(s)) { out("open nores\n"); return; }
    int buf = kz_resdim(s) == 4;
    REFIID iid = buf ? &IID_ID3D11Buffer : &IID_ID3D11Texture2D;
    IUnknown *o = NULL;
    HRESULT hr;
    if (nt) {
        ID3D11Device1 *d1 = NULL;
        hr = ID3D11Device_QueryInterface(dv, &IID_ID3D11Device1, (void **)&d1);
        if (SUCCEEDED(hr)) { hr = ID3D11Device1_OpenSharedResource1(d1, shared[s], iid, (void **)&o); ID3D11Device1_Release(d1); }
    } else hr = ID3D11Device_OpenSharedResource(dv, shared[s], iid, (void **)&o);
    if (FAILED(hr) || !o) { out("open hr %08lx\n", hr); return; }
    UINT got[11];
    memset(got, 0xcc, sizeof got);
    if (buf) ID3D11Buffer_GetDesc((ID3D11Buffer *)o, (D3D11_BUFFER_DESC *)got);
    else ID3D11Texture2D_GetDesc((ID3D11Texture2D *)o, (D3D11_TEXTURE2D_DESC *)got);
    kz_res11_put(d, o, buf ? 4 : 2);
    out("open =");
    for (int i = 0; i < (buf ? 6 : 11); i++) out(" %x", got[i]);
    out("\n");
}

/* km <res> acquire <key> <ms>: IDXGIKeyedMutex::AcquireSync; km <res> release <key>: ReleaseSync:
 * "km hr <hr>" ("km qi hr <hr>" for a resource without a keyed mutex) */
static void op_km(void) {
    int r = slot(1, SLOTS), acq = is(2, "acquire");
    if (!(acq || is(2, "release")) || ntok != 4 + acq) bad = 1;
    UINT64 key = (UINT64)(unsigned long)num(3);
    DWORD ms = acq ? (DWORD)num(4) : 0;
    if (bad || nodev11()) return;
    IUnknown *o = kz_res11(r);
    if (!o) { out("km nores\n"); return; }
    IDXGIKeyedMutex *k = NULL;
    HRESULT hr = IUnknown_QueryInterface(o, &IID_IDXGIKeyedMutex, (void **)&k);
    if (FAILED(hr)) { out("km qi hr %08lx\n", hr); return; }
    hr = acq ? IDXGIKeyedMutex_AcquireSync(k, key, ms) : IDXGIKeyedMutex_ReleaseSync(k, key);
    IDXGIKeyedMutex_Release(k);
    out("km hr %08lx\n", hr);
}

/* finish: an event query on each device of the case, waited for (GetData until S_OK), so that the
 * work each was given has run: "finish hr <hr>" when a query cannot be made */
static void op_finish(void) {
    if (ntok != 1) { bad = 1; return; }
    if (nodev11()) return;
    ID3D11Device *ds[2] = { dev11, dev11b };
    for (int i = 0; i < 2; i++) {
        if (!ds[i]) continue;
        D3D11_QUERY_DESC qd = { D3D11_QUERY_EVENT, 0 };
        ID3D11Query *q = NULL;
        HRESULT hr = ID3D11Device_CreateQuery(ds[i], &qd, &q);
        if (FAILED(hr)) { out("finish hr %08lx\n", hr); return; }
        ID3D11DeviceContext *c = immediate(ds[i]);
        ID3D11DeviceContext_End(c, (ID3D11Asynchronous *)q);
        BOOL done = FALSE;
        while (ID3D11DeviceContext_GetData(c, (ID3D11Asynchronous *)q, &done, sizeof done, 0) != S_OK) Sleep(0);
        ID3D11Query_Release(q);
    }
}

/* getdc <res> <discard>: IDXGISurface1::GetDC: "getdc hr <hr>"; the DC is kept for gdifill
 * gdifill <left> <top> <right> <bottom> <#RRGGBB>: FillRect on that DC with a solid brush
 * releasedc <res> [<left> <top> <right> <bottom>]: IDXGISurface1::ReleaseDC (NULL or the rect):
 *   "releasedc hr <hr>" */
static void op_dc(void) {
    if (is(0, "gdifill")) {
        RECT rc = { num(1), num(2), num(3), num(4) };
        COLORREF cr = color(5);
        if (ntok != 6 || bad) { bad = 1; return; }
        if (!heldc) { out("gdifill nodc\n"); return; }
        HBRUSH br = CreateSolidBrush(cr);
        FillRect(heldc, &rc, br);
        DeleteObject(br);
        GdiFlush();
        return;
    }
    int r = slot(1, SLOTS), get = is(0, "getdc");
    if (get ? ntok != 3 : (ntok != 2 && ntok != 6)) bad = 1;
    RECT rc = { 0, 0, 0, 0 };
    if (!get && ntok == 6) { rc.left = num(2); rc.top = num(3); rc.right = num(4); rc.bottom = num(5); }
    BOOL discard = get ? (BOOL)num(2) : FALSE;
    if (bad || nodev11()) return;
    IUnknown *o = kz_res11(r);
    if (!o) { out("%s nores\n", tok[0]); return; }
    IDXGISurface1 *s = NULL;
    HRESULT hr = IUnknown_QueryInterface(o, &IID_IDXGISurface1, (void **)&s);
    if (FAILED(hr)) { out("%s qi hr %08lx\n", tok[0], hr); return; }
    if (get) {
        HDC dc = NULL;
        hr = IDXGISurface1_GetDC(s, discard, &dc);
        if (SUCCEEDED(hr)) heldc = dc;
        out("getdc hr %08lx\n", hr);
    } else {
        hr = IDXGISurface1_ReleaseDC(s, ntok == 6 ? &rc : NULL);
        if (SUCCEEDED(hr)) heldc = NULL;
        out("releasedc hr %08lx\n", hr);
    }
    IDXGISurface1_Release(s);
}

/* rast1 <fill> <cull> <front ccw> <depth bias> <bias clamp> <slope bias> <depth clip> <scissor>
 *   <multisample> <aa lines> <forced sample count>: ID3D11Device1::CreateRasterizerState1, then
 *   RSSetState and GetDesc1: "rast1 = <the 11 words>" or "rast1 hr <hr>" */
static void op_rast1(void) {
    UINT v[11], got[11];
    for (int i = 0; i < 11; i++) v[i] = (UINT)num(1 + i);
    if (ntok != 12 || bad) { bad = 1; return; }
    if (nodev11()) return;
    ID3D11Device1 *d1 = NULL;
    HRESULT hr = ID3D11Device_QueryInterface(dev11, &IID_ID3D11Device1, (void **)&d1);
    if (FAILED(hr)) { out("rast1 qi hr %08lx\n", hr); return; }
    ID3D11RasterizerState1 *o = NULL;
    hr = ID3D11Device1_CreateRasterizerState1(d1, (D3D11_RASTERIZER_DESC1 *)v, &o);
    ID3D11Device1_Release(d1);
    if (FAILED(hr)) { out("rast1 hr %08lx\n", hr); return; }
    memset(got, 0xcc, sizeof got);
    ID3D11RasterizerState1_GetDesc1(o, (D3D11_RASTERIZER_DESC1 *)got);
    ID3D11DeviceContext_RSSetState(kz_ctx11(), (ID3D11RasterizerState *)o);
    ID3D11RasterizerState1_Release(o); /* (the context keeps it while it is set) */
    out("rast1 =");
    for (int i = 0; i < 11; i++) out(" %x", got[i]);
    out("\n");
}

/* the DXGI factory and adapter the case's device came from */
static IDXGIFactory2 *factory_of(ID3D11Device *d, IDXGIAdapter **pa) {
    IDXGIDevice *dd = NULL;
    IDXGIAdapter *a = NULL;
    IDXGIFactory2 *f = NULL;
    if (FAILED(ID3D11Device_QueryInterface(d, &IID_IDXGIDevice, (void **)&dd))) return NULL;
    HRESULT hr = IDXGIDevice_GetAdapter(dd, &a);
    IDXGIDevice_Release(dd);
    if (FAILED(hr)) return NULL;
    hr = IDXGIAdapter_GetParent(a, &IID_IDXGIFactory2, (void **)&f);
    if (pa) *pa = a;
    else IDXGIAdapter_Release(a);
    return SUCCEEDED(hr) ? f : NULL;
}

static void print_chain(const char *what) {
    DXGI_SWAP_CHAIN_DESC1 d;
    memset(&d, 0xcc, sizeof d);
    HRESULT hr = IDXGISwapChain1_GetDesc1(chain, &d);
    if (FAILED(hr)) { out("%s desc hr %08lx\n", what, hr); return; }
    out("%s = %x %x %x %x %x %x %x %x %x %x %x %x\n", what, d.Width, d.Height, d.Format, d.Stereo, d.SampleDesc.Count, d.SampleDesc.Quality,
        d.BufferUsage, d.BufferCount, d.Scaling, d.SwapEffect, d.AlphaMode, d.Flags);
}

/* sc11 <width> <height> <format> <stereo> <samples> <quality> <usage> <buffers> <scaling> <effect>
 * <alpha mode> <flags>: CreateSwapChainForHwnd (windowed) on the window with the case's device,
 * from the factory of its adapter (the case's earlier chain released first): "sc11 = <GetDesc1's
 * 12 fields>" or "sc11 hr <hr>" */
static void op_sc11(void) {
    if (ntok != 13) { bad = 1; return; }
    DXGI_SWAP_CHAIN_DESC1 d = { num(1), num(2), num(3), num(4), { num(5), num(6) }, num(7), num(8), num(9), num(10), num(11), num(12) };
    if (bad || nodev11()) return;
    if (chain) { IDXGISwapChain1_SetFullscreenState(chain, FALSE, NULL); IDXGISwapChain1_Release(chain); chain = NULL; }
    IDXGIFactory2 *f = factory_of(dev11, NULL);
    if (!f) { out("sc11 nofactory\n"); return; }
    HRESULT hr = IDXGIFactory2_CreateSwapChainForHwnd(f, (IUnknown *)dev11, kz_window(), &d, NULL, NULL, &chain);
    IDXGIFactory2_Release(f);
    if (FAILED(hr)) { chain = NULL; out("sc11 hr %08lx\n", hr); return; }
    print_chain("sc11");
}

/* sc11buf <i> <slot>: GetBuffer(i) as an ID3D11Texture2D into the resource slot: "sc11buf =" and
 * the description's 11 words, or "sc11buf hr <hr>" */
static void op_sc11buf(void) {
    UINT i = (UINT)num(1);
    int s = slot(2, SLOTS);
    if (ntok != 3 || bad) { bad = 1; return; }
    if (!chain) { out("nochain\n"); return; }
    ID3D11Texture2D *t = NULL;
    HRESULT hr = IDXGISwapChain1_GetBuffer(chain, i, &IID_ID3D11Texture2D, (void **)&t);
    if (FAILED(hr)) { out("sc11buf hr %08lx\n", hr); return; }
    UINT got[11];
    memset(got, 0xcc, sizeof got);
    ID3D11Texture2D_GetDesc(t, (D3D11_TEXTURE2D_DESC *)got);
    kz_res11_put(s, (IUnknown *)t, 2);
    out("sc11buf =");
    for (int k = 0; k < 11; k++) out(" %x", got[k]);
    out("\n");
}

/* the chain's current back buffer index (" index <i>", flip model chains: IDXGISwapChain3) */
static void print_index(void) {
    IDXGISwapChain3 *c3 = NULL;
    if (SUCCEEDED(IDXGISwapChain1_QueryInterface(chain, &IID_IDXGISwapChain3, (void **)&c3))) {
        DXGI_SWAP_CHAIN_DESC1 d;
        IDXGISwapChain1_GetDesc1(chain, &d);
        if (d.SwapEffect >= DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL) out(" index %x", IDXGISwapChain3_GetCurrentBackBufferIndex(c3));
        IDXGISwapChain3_Release(c3);
    }
    out("\n");
}

/* sc11present <sync interval> <flags>: Present: "present hr <hr>" [" index <i>"]
 * sc11present1 <sync> <flags> <scroll 0|1> <l t r b> <dx dy> <n> <n rects l t r b>: Present1 with
 *   those dirty rects and scroll: "present1 hr <hr>" [" index <i>"] */
static void op_sc11present(void) {
    if (is(0, "sc11present")) {
        UINT s = (UINT)num(1), f = (UINT)num(2);
        if (ntok != 3 || bad) { bad = 1; return; }
        if (!chain) { out("nochain\n"); return; }
        out("present hr %08lx", IDXGISwapChain1_Present(chain, s, f));
        print_index();
        return;
    }
    if (ntok < 11) { bad = 1; return; }
    UINT n = (UINT)num(10);
    if (n > 8 || ntok != 11 + 4 * (int)n) { bad = 1; return; }
    RECT r[8], sc = { num(4), num(5), num(6), num(7) };
    POINT off = { num(8), num(9) };
    for (UINT i = 0; i < n; i++) { r[i].left = num(11 + 4 * i); r[i].top = num(12 + 4 * i); r[i].right = num(13 + 4 * i); r[i].bottom = num(14 + 4 * i); }
    DXGI_PRESENT_PARAMETERS pp = { n, n ? r : NULL, num(3) ? &sc : NULL, num(3) ? &off : NULL };
    UINT s = (UINT)num(1), f = (UINT)num(2);
    if (bad) return;
    if (!chain) { out("nochain\n"); return; }
    out("present1 hr %08lx", IDXGISwapChain1_Present1(chain, s, f, &pp));
    print_index();
}

/* sc11count: GetLastPresentCount: "count hr <hr> <n>"
 * sc11stats: GetFrameStatistics: "stats hr <hr>" and, when it succeeds, " present <PresentCount
 *   minus GetLastPresentCount>" (the refresh counts and times are the screen's, not the API's) */
static void op_sc11count(void) {
    if (ntok != 1) { bad = 1; return; }
    if (!chain) { out("nochain\n"); return; }
    UINT n = 0xcccccccc;
    HRESULT hr = IDXGISwapChain1_GetLastPresentCount(chain, &n);
    if (is(0, "sc11count")) { out("count hr %08lx %x\n", hr, n); return; }
    DXGI_FRAME_STATISTICS st;
    memset(&st, 0xcc, sizeof st);
    HRESULT h2 = IDXGISwapChain1_GetFrameStatistics(chain, &st);
    out("stats hr %08lx", h2);
    if (SUCCEEDED(h2) && SUCCEEDED(hr)) out(" present %d", (int)(st.PresentCount - n));
    out("\n");
}

/* sc11resize <buffers> <width> <height> <format> <flags>: ResizeBuffers (the case's slots that
 * hold the chain's buffers released first), then as sc11: "resize = ..." or "resize hr <hr>" */
static void op_sc11resize(void) {
    if (ntok != 6) { bad = 1; return; }
    UINT n = (UINT)num(1), w = (UINT)num(2), h = (UINT)num(3), f = (UINT)num(4), fl = (UINT)num(5);
    if (bad) return;
    if (!chain) { out("nochain\n"); return; }
    for (int s = 0; s < SLOTS; s++) {
        IUnknown *o = kz_res11(s);
        if (!o) continue;
        IUnknown *p = NULL;
        IDXGIResource *r = NULL;
        if (FAILED(IUnknown_QueryInterface(o, &IID_IDXGIResource, (void **)&r))) continue;
        HRESULT hr = IDXGIResource_GetParent(r, &IID_IDXGISwapChain1, (void **)&p);
        IDXGIResource_Release(r);
        if (SUCCEEDED(hr)) { IUnknown_Release(p); kz_res11_put(s, NULL, 0); }
    }
    ID3D11DeviceContext_ClearState(immediate(dev11));
    ID3D11DeviceContext_Flush(immediate(dev11));
    HRESULT hr = IDXGISwapChain1_ResizeBuffers(chain, n, w, h, f, fl);
    if (FAILED(hr)) { out("resize hr %08lx\n", hr); return; }
    print_chain("resize");
}

/* sc11output: GetContainingOutput: "output hr <hr>", kept for "modes" and "closest" when it
 * succeeds
 * sc11full <0|1>: SetFullscreenState(state, NULL), then GetFullscreenState: "full hr <hr> get
 *   <hr> <state>"
 * sc11target <width> <height> <refresh numerator> <denominator> <format>: ResizeTarget:
 *   "target hr <hr>" */
static void op_sc11screen(void) {
    if (is(0, "sc11output")) {
        if (ntok != 1) { bad = 1; return; }
        if (!chain) { out("nochain\n"); return; }
        if (output) { IDXGIOutput_Release(output); output = NULL; }
        HRESULT hr = IDXGISwapChain1_GetContainingOutput(chain, &output);
        if (FAILED(hr)) output = NULL;
        out("output hr %08lx\n", hr);
    } else if (is(0, "sc11full")) {
        BOOL st = (BOOL)num(1), got = 0xcccccccc;
        if (ntok != 2 || bad) { bad = 1; return; }
        if (!chain) { out("nochain\n"); return; }
        HRESULT hr = IDXGISwapChain1_SetFullscreenState(chain, st, NULL);
        HRESULT g = IDXGISwapChain1_GetFullscreenState(chain, &got, NULL);
        out("full hr %08lx get %08lx %x\n", hr, g, got);
    } else {
        DXGI_MODE_DESC m = { num(1), num(2), { num(3), num(4) }, num(5), 0, 0 };
        if (ntok != 6 || bad) { bad = 1; return; }
        if (!chain) { out("nochain\n"); return; }
        out("target hr %08lx\n", IDXGISwapChain1_ResizeTarget(chain, &m));
    }
}

/* the output for modes / closest: the chain's containing output (sc11output), else the first
 * output of the case's device's adapter, else of the factory's adapters in order: "modes nooutput"
 * when none has one */
static IDXGIOutput *any_output(void) {
    if (output) return output;
    IDXGIAdapter *a = NULL;
    IDXGIFactory2 *f = factory_of(dev11, &a);
    if (a && SUCCEEDED(IDXGIAdapter_EnumOutputs(a, 0, &output))) {
        IDXGIAdapter_Release(a);
        if (f) IDXGIFactory2_Release(f);
        out("output adapter dev\n");
        return output;
    }
    if (a) IDXGIAdapter_Release(a);
    output = NULL;
    for (UINT i = 0; f && i < 16; i++) {
        IDXGIAdapter *b = NULL;
        if (FAILED(IDXGIFactory2_EnumAdapters(f, i, &b))) break;
        HRESULT hr = IDXGIAdapter_EnumOutputs(b, 0, &output);
        IDXGIAdapter_Release(b);
        if (SUCCEEDED(hr)) { out("output adapter %u\n", i); break; }
        output = NULL;
    }
    if (f) IDXGIFactory2_Release(f);
    return output;
}

/* modes <format> <flags>: GetDisplayModeList of that output: "modes hr <hr>" or "modes <n>" and
 * each mode as "mode <width> <height> <numerator> <denominator> <scanline ordering> <scaling>"
 * (at most 512)
 * closest <width> <height> <numerator> <denominator> <format> <scanline ordering> <scaling> [dev]:
 *   FindClosestMatchingMode (the concerned device the case's, with dev): "closest = <the mode's
 *   7 fields>" or "closest hr <hr>" */
static void op_modes(void) {
    if (nodev11()) return;
    if (is(0, "modes")) {
        UINT f = (UINT)num(1), fl = (UINT)num(2), n = 0;
        if (ntok != 3 || bad) { bad = 1; return; }
        IDXGIOutput *o = any_output();
        if (!o) { out("modes nooutput\n"); return; }
        HRESULT hr = IDXGIOutput_GetDisplayModeList(o, f, fl, &n, NULL);
        if (FAILED(hr)) { out("modes hr %08lx\n", hr); return; }
        static DXGI_MODE_DESC m[512];
        if (n > 512) n = 512;
        hr = IDXGIOutput_GetDisplayModeList(o, f, fl, &n, m);
        if (FAILED(hr) && hr != DXGI_ERROR_MORE_DATA) { out("modes hr %08lx\n", hr); return; }
        out("modes %u\n", n);
        for (UINT i = 0; i < n; i++)
            out("mode %u %u %u %u %u %u\n", m[i].Width, m[i].Height, m[i].RefreshRate.Numerator, m[i].RefreshRate.Denominator, m[i].ScanlineOrdering, m[i].Scaling);
        return;
    }
    int withdev = is(8, "dev");
    if (ntok != 8 + withdev) { bad = 1; return; }
    DXGI_MODE_DESC want = { num(1), num(2), { num(3), num(4) }, num(5), num(6), num(7) }, got;
    if (bad) return;
    IDXGIOutput *o = any_output();
    if (!o) { out("closest nooutput\n"); return; }
    memset(&got, 0xcc, sizeof got);
    HRESULT hr = IDXGIOutput_FindClosestMatchingMode(o, &want, &got, withdev ? (IUnknown *)dev11 : NULL);
    if (FAILED(hr)) { out("closest hr %08lx\n", hr); return; }
    out("closest = %u %u %u %u %u %u %u\n", got.Width, got.Height, got.RefreshRate.Numerator, got.RefreshRate.Denominator, got.Format, got.ScanlineOrdering, got.Scaling);
}

static const struct kz_op d3dsync_ops[] = {
    { "map", op_map },
    { "deferred", op_deferred },
    { "device11b", op_device11b },
    { "share", op_share },
    { "open", op_open },
    { "km", op_km },
    { "finish", op_finish },
    { "getdc", op_dc },
    { "gdifill", op_dc },
    { "releasedc", op_dc },
    { "rast1", op_rast1 },
    { "sc11", op_sc11 },
    { "sc11buf", op_sc11buf },
    { "sc11present", op_sc11present },
    { "sc11present1", op_sc11present },
    { "sc11count", op_sc11count },
    { "sc11stats", op_sc11count },
    { "sc11resize", op_sc11resize },
    { "sc11output", op_sc11screen },
    { "sc11full", op_sc11screen },
    { "sc11target", op_sc11screen },
    { "modes", op_modes },
    { "closest", op_modes },
    { 0 },
};
const struct kz_api d3dsync_api = { "d3dsync", d3dsync_ops, kz_d3dsync_reset };
