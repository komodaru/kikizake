#include "core.h"
#include <d2d1.h>
#include <wincodec.h>
/* Direct2D (d2d1.dll loaded when a case first asks for it): the matrix and math helpers d2d1.dll
 * exports, stroke styles, geometries (bounds, hit tests, area, length, relations, the path
 * geometry's sink and its states) and drawing into a WIC bitmap (32bppPBGRA, the software
 * rasterizer). Every float a line gives is a decimal or 0x<its bits>; every float printed is
 * its bits in hex. Ops start with "d2". */

static HRESULT (WINAPI *create_factory)(D2D1_FACTORY_TYPE, REFIID, const D2D1_FACTORY_OPTIONS *, void **);
static ID2D1Factory *fac;
static HMODULE d2;
static int tried;
static const GUID iid_factory = { 0x06152247, 0x6f50, 0x465a, { 0x92, 0x45, 0x11, 0x8b, 0xfd, 0x3b, 0x60, 0x07 } };

#define GEOMS 8
static ID2D1Geometry *geom[GEOMS];
static ID2D1PathGeometry *sinkpath;
static ID2D1GeometrySink *sink;
static ID2D1RenderTarget *rt;
static IWICBitmap *bmp;
static IWICImagingFactory *wicf;
static int tw, th;
#define BMPS 4
static ID2D1Bitmap *bm[BMPS];
static ID2D1DrawingStateBlock *state;
static ID2D1Layer *layer;

/* Resources attached to the suspended render target. Geometry belongs to the factory. */
struct compatible_scope {
    ID2D1RenderTarget *parent;
    ID2D1BitmapRenderTarget *child;
    ID2D1Bitmap *bitmaps[BMPS];
    ID2D1DrawingStateBlock *state;
    ID2D1Layer *layer;
    struct compatible_scope *outer;
};
static struct compatible_scope *scope;

static void drop_target_things(void) {
    for (int i = 0; i < BMPS; i++)
        if (bm[i]) { ID2D1Bitmap_Release(bm[i]); bm[i] = NULL; }
    if (state) { ID2D1DrawingStateBlock_Release(state); state = NULL; }
    if (layer) { ID2D1Layer_Release(layer); layer = NULL; }
}

static void restore_parent(void) {
    struct compatible_scope *finished = scope;
    drop_target_things();
    ID2D1BitmapRenderTarget_Release(finished->child);
    rt = finished->parent;
    memcpy(bm, finished->bitmaps, sizeof bm);
    state = finished->state;
    layer = finished->layer;
    scope = finished->outer;
    free(finished);
}

static void *d2fn(const char *n) {
    if (!tried) {
        tried = 1;
        d2 = LoadLibraryA("d2d1.dll");
        if (d2) create_factory = (void *)GetProcAddress(d2, "D2D1CreateFactory");
        if (create_factory && FAILED(create_factory(D2D1_FACTORY_TYPE_SINGLE_THREADED, &iid_factory, NULL, (void **)&fac))) fac = NULL;
    }
    return d2 ? (void *)GetProcAddress(d2, n) : NULL;
}
static ID2D1Factory *factory(void) {
    d2fn("D2D1CreateFactory");
    return fac;
}

static void d2d_reset(void) {
    while (scope) {
        ID2D1RenderTarget_EndDraw(rt, NULL, NULL);
        restore_parent();
    }
    drop_target_things();
    if (rt) { ID2D1RenderTarget_EndDraw(rt, NULL, NULL); ID2D1RenderTarget_Release(rt); rt = NULL; }
    if (bmp) { IWICBitmap_Release(bmp); bmp = NULL; }
    if (sink) { ID2D1GeometrySink_Release(sink); sink = NULL; }
    if (sinkpath) { ID2D1PathGeometry_Release(sinkpath); sinkpath = NULL; }
    for (int i = 0; i < GEOMS; i++)
        if (geom[i]) { ID2D1Geometry_Release(geom[i]); geom[i] = NULL; }
}

/* token i as a float: a decimal, or 0x<bits> */
static float fl(int i) {
    if (i >= ntok) { bad = 1; return 0; }
    char *e;
    float f;
    if (tok[i][0] == '0' && tok[i][1] == 'x') {
        unsigned v = (unsigned)strtoul(tok[i], &e, 16);
        memcpy(&f, &v, 4);
    } else f = (float)strtod(tok[i], &e);
    if (*e) bad = 1;
    return f;
}
static unsigned bits(float f) { unsigned v; memcpy(&v, &f, 4); return v; }
static void outf(float f) { out(" %08x", bits(f)); }
static void matrix(int at, D2D1_MATRIX_3X2_F *m) {
    m->_11 = fl(at); m->_12 = fl(at + 1); m->_21 = fl(at + 2); m->_22 = fl(at + 3); m->_31 = fl(at + 4); m->_32 = fl(at + 5);
}
static void outm(const D2D1_MATRIX_3X2_F *m) {
    outf(m->_11); outf(m->_12); outf(m->_21); outf(m->_22); outf(m->_31); outf(m->_32);
}
/* "<color>": 4 tokens r g b a, each 0..255, as float / 255 */
static D2D1_COLOR_F color4(int at) {
    D2D1_COLOR_F c = { num(at) / 255.0f, num(at + 1) / 255.0f, num(at + 2) / 255.0f, num(at + 3) / 255.0f };
    return c;
}

/* ---------------------------------------------------------------------------------------- */
/* d2d1.dll's functions */

/* d2rot <angle> <cx> <cy>: D2D1MakeRotateMatrix -> "rot <m11 m12 m21 m22 dx dy>" */
static void op_rot(void) {
    void (WINAPI *f)(FLOAT, D2D1_POINT_2F, D2D1_MATRIX_3X2_F *) = d2fn("D2D1MakeRotateMatrix");
    D2D1_POINT_2F c = { fl(2), fl(3) };
    float a = fl(1);
    if (bad || ntok != 4) { bad = 1; return; }
    if (!f) { out("rot none\n"); return; }
    D2D1_MATRIX_3X2_F m;
    f(a, c, &m);
    out("rot"); outm(&m); out("\n");
}
/* d2skew <ax> <ay> <cx> <cy>: D2D1MakeSkewMatrix -> "skew <matrix>" */
static void op_skew(void) {
    void (WINAPI *f)(FLOAT, FLOAT, D2D1_POINT_2F, D2D1_MATRIX_3X2_F *) = d2fn("D2D1MakeSkewMatrix");
    D2D1_POINT_2F c = { fl(3), fl(4) };
    float ax = fl(1), ay = fl(2);
    if (bad || ntok != 5) { bad = 1; return; }
    if (!f) { out("skew none\n"); return; }
    D2D1_MATRIX_3X2_F m;
    f(ax, ay, c, &m);
    out("skew"); outm(&m); out("\n");
}
/* d2inv <matrix>: D2D1IsMatrixInvertible, then D2D1InvertMatrix -> "inv <is> <ret> <matrix after>" */
static void op_inv(void) {
    BOOL (WINAPI *isinv)(const D2D1_MATRIX_3X2_F *) = d2fn("D2D1IsMatrixInvertible");
    BOOL (WINAPI *inv)(D2D1_MATRIX_3X2_F *) = d2fn("D2D1InvertMatrix");
    D2D1_MATRIX_3X2_F m;
    matrix(1, &m);
    if (bad || ntok != 7) { bad = 1; return; }
    if (!isinv || !inv) { out("inv none\n"); return; }
    int a = isinv(&m) != 0;
    int b = inv(&m) != 0;
    out("inv %d %d", a, b); outm(&m); out("\n");
}
/* d2sincos <angle>: D2D1SinCos -> "sincos <s> <c>"; d2tan <angle>: D2D1Tan; d2vec3 x y z:
 * D2D1Vec3Length (Windows 8's d2d1.dll; "none" before) */
static void op_sincos(void) {
    void (WINAPI *f)(FLOAT, FLOAT *, FLOAT *) = d2fn("D2D1SinCos");
    float a = fl(1), s = 0, c = 0;
    if (bad || ntok != 2) { bad = 1; return; }
    if (!f) { out("sincos none\n"); return; }
    f(a, &s, &c);
    out("sincos"); outf(s); outf(c); out("\n");
}
static void op_tan(void) {
    FLOAT (WINAPI *f)(FLOAT) = d2fn("D2D1Tan");
    float a = fl(1);
    if (bad || ntok != 2) { bad = 1; return; }
    if (!f) { out("tan none\n"); return; }
    out("tan"); outf(f(a)); out("\n");
}
static void op_vec3(void) {
    FLOAT (WINAPI *f)(FLOAT, FLOAT, FLOAT) = d2fn("D2D1Vec3Length");
    float x = fl(1), y = fl(2), z = fl(3);
    if (bad || ntok != 4) { bad = 1; return; }
    if (!f) { out("vec3 none\n"); return; }
    out("vec3"); outf(f(x, y, z)); out("\n");
}
/* d2cs <from> <to> <r g b a as floats>: D2D1ConvertColorSpace (0 custom, 1 sRGB, 2 scRGB) ->
 * "cs <r g b a>" */
static void op_cs(void) {
    D2D1_COLOR_F (WINAPI *f)(int, int, const D2D1_COLOR_F *) = d2fn("D2D1ConvertColorSpace");
    long a = num(1), b = num(2);
    D2D1_COLOR_F c = { fl(3), fl(4), fl(5), fl(6) };
    if (bad || ntok != 7) { bad = 1; return; }
    if (!f) { out("cs none\n"); return; }
    D2D1_COLOR_F r = f((int)a, (int)b, &c);
    out("cs"); outf(r.r); outf(r.g); outf(r.b); outf(r.a); out("\n");
}

/* ---------------------------------------------------------------------------------------- */
/* stroke styles */

static HRESULT create_stroke_style(int at, int dash_at, ID2D1StrokeStyle **style) {
    D2D1_STROKE_STYLE_PROPERTIES p = { num(at), num(at + 1), num(at + 2), num(at + 3),
        fl(at + 4), num(at + 5), fl(at + 6) };
    float dashes[32];
    int n = ntok - dash_at;
    if (n < 0 || n > 32) { bad = 1; return E_INVALIDARG; }
    for (int i = 0; i < n; i++) dashes[i] = fl(dash_at + i);
    if (bad) return E_INVALIDARG;
    return ID2D1Factory_CreateStrokeStyle(fac, &p, n ? dashes : NULL, n, style);
}

/* d2stroke <startcap> <endcap> <dashcap> <join> <miter> <dashstyle> <offset> [dashes...]:
 * CreateStrokeStyle (dashes NULL when none) -> "stroke hr <hr>" or
 * "stroke = <start end dash join> <miter> <style> <offset> <count> <dashes GetDashes gives>" */
static void op_stroke(void) {
    if (!factory()) { out("stroke none\n"); return; }
    ID2D1StrokeStyle *s = NULL;
    HRESULT hr = create_stroke_style(1, 8, &s);
    if (bad) return;
    if (FAILED(hr) || !s) { out("stroke hr %08lx\n", hr); return; }
    out("stroke = %d %d %d %d", ID2D1StrokeStyle_GetStartCap(s), ID2D1StrokeStyle_GetEndCap(s), ID2D1StrokeStyle_GetDashCap(s), ID2D1StrokeStyle_GetLineJoin(s));
    outf(ID2D1StrokeStyle_GetMiterLimit(s));
    out(" %d", ID2D1StrokeStyle_GetDashStyle(s));
    outf(ID2D1StrokeStyle_GetDashOffset(s));
    UINT32 k = ID2D1StrokeStyle_GetDashesCount(s);
    out(" %u", k);
    float g[64];
    if (k <= 64) {
        ID2D1StrokeStyle_GetDashes(s, g, k);
        for (UINT32 i = 0; i < k; i++) outf(g[i]);
    }
    out("\n");
    ID2D1StrokeStyle_Release(s);
}

/* ---------------------------------------------------------------------------------------- */
/* geometries: slots 0..7 */

static int slot(int i) {
    long g = num(i);
    if (g < 0 || g >= GEOMS) { bad = 1; return 0; }
    return (int)g;
}
static void put(int g, void *o) {
    if (geom[g]) ID2D1Geometry_Release(geom[g]);
    geom[g] = o;
}
static ID2D1Geometry *get(int i) {
    int g = slot(i);
    if (bad) return NULL;
    if (!geom[g]) out("nogeom\n");
    return geom[g];
}

/* d2rect <g> l t r b, d2ell <g> cx cy rx ry, d2rrect <g> l t r b rx ry -> "<op> <hr>" */
static void op_rect(void) {
    int g = slot(1);
    D2D1_RECT_F r = { fl(2), fl(3), fl(4), fl(5) };
    if (bad || ntok != 6) { bad = 1; return; }
    if (!factory()) { out("rect none\n"); return; }
    ID2D1RectangleGeometry *o = NULL;
    HRESULT hr = ID2D1Factory_CreateRectangleGeometry(fac, &r, &o);
    put(g, o);
    out("rect %08lx\n", hr);
}
static void op_ell(void) {
    int g = slot(1);
    D2D1_ELLIPSE e = { { fl(2), fl(3) }, fl(4), fl(5) };
    if (bad || ntok != 6) { bad = 1; return; }
    if (!factory()) { out("ell none\n"); return; }
    ID2D1EllipseGeometry *o = NULL;
    HRESULT hr = ID2D1Factory_CreateEllipseGeometry(fac, &e, &o);
    put(g, o);
    out("ell %08lx\n", hr);
}
static void op_rrect(void) {
    int g = slot(1);
    D2D1_ROUNDED_RECT r = { { fl(2), fl(3), fl(4), fl(5) }, fl(6), fl(7) };
    if (bad || ntok != 8) { bad = 1; return; }
    if (!factory()) { out("rrect none\n"); return; }
    ID2D1RoundedRectangleGeometry *o = NULL;
    HRESULT hr = ID2D1Factory_CreateRoundedRectangleGeometry(fac, &r, &o);
    put(g, o);
    out("rrect %08lx\n", hr);
}
/* d2xf <g> <source g> <matrix>: CreateTransformedGeometry -> "xf <hr>" */
static void op_xf(void) {
    int g = slot(1);
    ID2D1Geometry *src = get(2);
    D2D1_MATRIX_3X2_F m;
    matrix(3, &m);
    if (bad || ntok != 9) { bad = 1; return; }
    if (!src) return;
    ID2D1TransformedGeometry *o = NULL;
    HRESULT hr = ID2D1Factory_CreateTransformedGeometry(fac, src, &m, &o);
    put(g, o);
    out("xf %08lx\n", hr);
}
/* d2path <g> alt|wind <figures>: m/h x y begins a filled/hollow figure; x y adds a line,
 * c x1 y1 x2 y2 x3 y3 adds a cubic, and z/o ends a closed/open figure.
 * Output: "path <Open's hr> <Close's hr>". */
static void op_path(void) {
    int g = slot(1);
    int wind = is(2, "wind");
    if (bad || (!wind && !is(2, "alt"))) { bad = 1; return; }
    /* (checked before anything is made) */
    int infig = 0;
    for (int i = 3; i < ntok; i++) {
        if (is(i, "m") || is(i, "h")) { if (infig) bad = 1; fl(i + 1); fl(i + 2); i += 2; infig = 1; }
        else if (is(i, "z") || is(i, "o")) { if (!infig) bad = 1; infig = 0; }
        else if (is(i, "c")) {
            if (!infig) bad = 1;
            for (int j = 1; j <= 6; j++) fl(i + j);
            i += 6;
        }
        else { if (!infig) bad = 1; fl(i); fl(i + 1); i++; }
    }
    if (bad || infig) { bad = 1; return; }
    if (!factory()) { out("path none\n"); return; }
    ID2D1PathGeometry *p = NULL;
    ID2D1GeometrySink *s = NULL;
    HRESULT hr = ID2D1Factory_CreatePathGeometry(fac, &p);
    if (FAILED(hr)) { out("path hr %08lx\n", hr); return; }
    HRESULT ho = ID2D1PathGeometry_Open(p, &s), hc = 0;
    if (SUCCEEDED(ho)) {
        ID2D1GeometrySink_SetFillMode(s, wind ? D2D1_FILL_MODE_WINDING : D2D1_FILL_MODE_ALTERNATE);
        for (int i = 3; i < ntok; i++) {
            if (is(i, "m") || is(i, "h")) {
                D2D1_POINT_2F q = { fl(i + 1), fl(i + 2) };
                ID2D1GeometrySink_BeginFigure(s, q, is(i, "h") ? D2D1_FIGURE_BEGIN_HOLLOW : D2D1_FIGURE_BEGIN_FILLED);
                i += 2;
            } else if (is(i, "z") || is(i, "o")) ID2D1GeometrySink_EndFigure(s, is(i, "z") ? D2D1_FIGURE_END_CLOSED : D2D1_FIGURE_END_OPEN);
            else if (is(i, "c")) {
                D2D1_BEZIER_SEGMENT cubic = {
                    { fl(i + 1), fl(i + 2) }, { fl(i + 3), fl(i + 4) }, { fl(i + 5), fl(i + 6) }
                };
                ID2D1GeometrySink_AddBezier(s, &cubic);
                i += 6;
            }
            else {
                D2D1_POINT_2F q = { fl(i), fl(i + 1) };
                ID2D1GeometrySink_AddLine(s, q);
                i++;
            }
        }
        hc = ID2D1GeometrySink_Close(s);
        ID2D1GeometrySink_Release(s);
    }
    put(g, p);
    out("path %08lx %08lx\n", ho, hc);
}

/* d2sink <step>...: one path geometry (made on the first step, kept for the case) driven step
 * by step: open, begin x y, line x y, end, close, fill alt|wind, count. Prints "sink" and for
 * open, close and count their results (count: GetFigureCount's hr and count, GetSegmentCount's) */
static void op_sink(void) {
    if (!factory()) { out("sink none\n"); return; }
    if (!sinkpath && FAILED(ID2D1Factory_CreatePathGeometry(fac, &sinkpath))) { sinkpath = NULL; out("sink none\n"); return; }
    out("sink");
    for (int i = 1; i < ntok && !bad; i++) {
        if (is(i, "open")) {
            ID2D1GeometrySink *s = NULL;
            HRESULT hr = ID2D1PathGeometry_Open(sinkpath, &s);
            out(" open %08lx", hr);
            if (SUCCEEDED(hr) && s) { if (sink) ID2D1GeometrySink_Release(sink); sink = s; }
        } else if (is(i, "close")) {
            if (!sink) { out(" close -"); continue; }
            out(" close %08lx", ID2D1GeometrySink_Close(sink));
        } else if (is(i, "count")) {
            UINT32 f = 0xdead, n = 0xdead;
            HRESULT a = ID2D1PathGeometry_GetFigureCount(sinkpath, &f), b = ID2D1PathGeometry_GetSegmentCount(sinkpath, &n);
            out(" count %08lx %u %08lx %u", a, f, b, n);
        } else if (is(i, "begin") || is(i, "line")) {
            D2D1_POINT_2F q = { fl(i + 1), fl(i + 2) };
            if (bad) break;
            if (sink && is(i, "begin")) ID2D1GeometrySink_BeginFigure(sink, q, D2D1_FIGURE_BEGIN_FILLED);
            else if (sink) ID2D1GeometrySink_AddLine(sink, q);
            i += 2;
        } else if (is(i, "end")) {
            if (sink) ID2D1GeometrySink_EndFigure(sink, D2D1_FIGURE_END_CLOSED);
        } else if (is(i, "fill")) {
            if (!is(i + 1, "alt") && !is(i + 1, "wind")) { bad = 1; break; }
            if (sink) ID2D1GeometrySink_SetFillMode(sink, is(i + 1, "wind") ? D2D1_FILL_MODE_WINDING : D2D1_FILL_MODE_ALTERNATE);
            i++;
        } else bad = 1;
    }
    out("\n");
}

/* d2bounds <g> [matrix]: GetBounds (world transform NULL without one) -> "bounds <hr> l t r b" */
static void op_bounds(void) {
    ID2D1Geometry *g = get(1);
    D2D1_MATRIX_3X2_F m;
    int hasm = ntok > 2;
    if (hasm) matrix(2, &m);
    if (bad || (ntok != 2 && ntok != 8)) { bad = 1; return; }
    if (!g) return;
    D2D1_RECT_F r = { 0, 0, 0, 0 };
    HRESULT hr = g->lpVtbl->GetBounds(g, hasm ? &m : NULL, &r);
    out("bounds %08lx", hr); outf(r.left); outf(r.top); outf(r.right); outf(r.bottom); out("\n");
}
/* d2in <g> x y [tolerance]: FillContainsPoint (no transform; tolerance 0.25 when not given) ->
 * "in <hr> <0|1>" */
static void op_in(void) {
    ID2D1Geometry *g = get(1);
    D2D1_POINT_2F q = { fl(2), fl(3) };
    float tol = ntok > 4 ? fl(4) : D2D1_DEFAULT_FLATTENING_TOLERANCE;
    if (bad || (ntok != 4 && ntok != 5)) { bad = 1; return; }
    if (!g) return;
    BOOL c = 7;
    HRESULT hr = g->lpVtbl->FillContainsPoint(g, q, NULL, tol, &c);
    out("in %08lx %d\n", hr, c);
}
/* d2area <g> [tolerance], d2len <g> [tolerance]: ComputeArea / ComputeLength (no transform,
 * tolerance 0.25 when not given) -> "area <hr> <v>" */
static void op_area(void) {
    ID2D1Geometry *g = get(1);
    float tol = ntok > 2 ? fl(2) : D2D1_DEFAULT_FLATTENING_TOLERANCE;
    if (bad || ntok > 3) { bad = 1; return; }
    if (!g) return;
    float v = -1;
    HRESULT hr = is(0, "d2area") ? g->lpVtbl->ComputeArea(g, NULL, tol, &v) : g->lpVtbl->ComputeLength(g, NULL, tol, &v);
    out("%s %08lx", is(0, "d2area") ? "area" : "len", hr); outf(v); out("\n");
}
/* d2cmp <a> <b>: a's CompareWithGeometry(b) (no transform, tolerance 0.25) -> "cmp <hr> <relation>" */
static void op_cmp(void) {
    ID2D1Geometry *a = get(1), *b = get(2);
    if (bad || ntok != 3) { bad = 1; return; }
    if (!a || !b) return;
    D2D1_GEOMETRY_RELATION r = 77;
    HRESULT hr = a->lpVtbl->CompareWithGeometry(a, b, NULL, D2D1_DEFAULT_FLATTENING_TOLERANCE, &r);
    out("cmp %08lx %d\n", hr, r);
}
/* d2count <g>: a path geometry's GetFigureCount and GetSegmentCount -> "count <hr> <n> <hr> <n>" */
static void op_count(void) {
    ID2D1Geometry *g = get(1);
    if (bad || ntok != 2) { bad = 1; return; }
    if (!g) return;
    static const GUID iid_path = { 0x2cd906a5, 0x12e2, 0x11dc, { 0x9f, 0xed, 0x00, 0x11, 0x43, 0xa0, 0x55, 0xf9 } };
    ID2D1PathGeometry *p = NULL;
    if (FAILED(ID2D1Geometry_QueryInterface(g, &iid_path, (void **)&p)) || !p) { out("count nopath\n"); return; }
    UINT32 f = 0xdead, n = 0xdead;
    HRESULT a = ID2D1PathGeometry_GetFigureCount(p, &f), b = ID2D1PathGeometry_GetSegmentCount(p, &n);
    out("count %08lx %u %08lx %u\n", a, f, b, n);
    ID2D1PathGeometry_Release(p);
}


/* ---------------------------------------------------------------------------------------- */
/* what a geometry gives a sink: Simplify, Outline, Widen, CombineWithGeometry, Tessellate */

/* a sink that prints each call: " F <mode>" " S <flags>" " B x y <begin>" " L x y" " C x1 y1 x2 y2
 * x3 y3" " E <end>" " Z" (Close), " T <6 floats>" (a triangle) */
static HRESULT WINAPI ks_qi(void *t, REFIID r, void **o) { *o = t; return S_OK; }
static ULONG WINAPI ks_ref(void *t) { return 1; }
static void WINAPI ks_fill(void *t, D2D1_FILL_MODE m) { out(" F %d", m); }
static void WINAPI ks_flags(void *t, D2D1_PATH_SEGMENT f) { out(" S %d", f); }
static void WINAPI ks_begin(void *t, D2D1_POINT_2F p, D2D1_FIGURE_BEGIN b) { out(" B"); outf(p.x); outf(p.y); out(" %d", b); }
static void WINAPI ks_lines(void *t, const D2D1_POINT_2F *p, UINT n) {
    for (UINT i = 0; i < n; i++) { out(" L"); outf(p[i].x); outf(p[i].y); }
}
static void WINAPI ks_beziers(void *t, const D2D1_BEZIER_SEGMENT *b, UINT n) {
    for (UINT i = 0; i < n; i++) { out(" C"); outf(b[i].point1.x); outf(b[i].point1.y); outf(b[i].point2.x); outf(b[i].point2.y); outf(b[i].point3.x); outf(b[i].point3.y); }
}
static void WINAPI ks_end(void *t, D2D1_FIGURE_END e) { out(" E %d", e); }
static HRESULT WINAPI ks_close(void *t) { out(" Z"); return S_OK; }
static void WINAPI ks_tris(void *t, const D2D1_TRIANGLE *tr, UINT n) {
    for (UINT i = 0; i < n; i++) { out(" T"); outf(tr[i].point1.x); outf(tr[i].point1.y); outf(tr[i].point2.x); outf(tr[i].point2.y); outf(tr[i].point3.x); outf(tr[i].point3.y); }
}
static void *ks_vt[] = { ks_qi, ks_ref, ks_ref, ks_fill, ks_flags, ks_begin, ks_lines, ks_beziers, ks_end, ks_close };
static void *ks_tvt[] = { ks_qi, ks_ref, ks_ref, ks_tris, ks_close };
static struct { void **vt; } ksink = { ks_vt }, ktess = { ks_tvt };

/* d2simp <g> cubics|lines [tolerance]: Simplify (no transform; tolerance 0.25 when not given);
 * d2outline <g> [tolerance]: Outline; d2widen <g> <width> [tolerance] [matrix]: Widen;
 * d2combine <a> <b> union|intersect|xor|exclude [tolerance]: a's CombineWithGeometry(b);
 * d2tess <g> [tolerance]: Tessellate. Each prints "<op> <hr>" and then on the same line what the
 * sink was given */
static void op_simp(void) {
    int combine = is(0, "d2combine"), simp = is(0, "d2simp"), widen = is(0, "d2widen"), tess = is(0, "d2tess");
    ID2D1Geometry *g = get(1), *b = NULL;
    int at = 2, opt = 0, mode = 0;
    float width = 0;
    if (simp) { opt = is(2, "lines"); if (!opt && !is(2, "cubics")) bad = 1; at = 3; }
    if (widen) { width = fl(2); at = 3; }
    if (combine) {
        b = get(2);
        static const char *modes[] = { "union", "intersect", "xor", "exclude" };
        for (mode = 0; mode < 4 && !is(3, modes[mode]); mode++) {}
        if (mode == 4) bad = 1;
        at = 4;
    }
    D2D1_MATRIX_3X2_F world;
    const D2D1_MATRIX_3X2_F *transform = NULL;
    int tol_at = at;
    if (widen && (ntok == at + 6 || ntok == at + 7)) {
        matrix(ntok - 6, &world);
        transform = &world;
        at = ntok - 6;
    }
    float tol = (transform ? at > tol_at : ntok > at) ? fl(tol_at) : D2D1_DEFAULT_FLATTENING_TOLERANCE;
    if (bad || (!transform && ntok > at + 1)) { bad = 1; return; }
    if (!g || (combine && !b)) return;
    out("%s", tok[0] + 2);
    HRESULT hr;
    void *s = tess ? (void *)&ktess : (void *)&ksink;
    if (simp) hr = g->lpVtbl->Simplify(g, opt, NULL, tol, s);
    else if (widen) hr = g->lpVtbl->Widen(g, width, NULL, transform, tol, s);
    else if (combine) hr = g->lpVtbl->CombineWithGeometry(g, b, mode, NULL, tol, s);
    else if (tess) hr = g->lpVtbl->Tessellate(g, NULL, tol, s);
    else hr = g->lpVtbl->Outline(g, NULL, tol, s);
    out(" hr %08lx\n", hr);
}

/* d2widenstyle <g> <width> <tolerance> <stroke-style properties>
 * [matrix] [dashes <length>...]. The seven properties have d2stroke's order. */
static void op_widenstyle(void) {
    ID2D1Geometry *g = get(1);
    float width = fl(2), tol = fl(3);
    int at = 11;
    D2D1_MATRIX_3X2_F world;
    const D2D1_MATRIX_3X2_F *transform = NULL;
    if (ntok > at && !is(at, "dashes")) {
        matrix(at, &world);
        transform = &world;
        at += 6;
    }
    if (ntok != at) {
        if (ntok <= at + 1 || !is(at, "dashes")) { bad = 1; return; }
        at++;
    }
    if (bad || !g) return;
    ID2D1StrokeStyle *style = NULL;
    HRESULT hr = create_stroke_style(4, at, &style);
    if (bad) return;
    if (FAILED(hr) || !style) { out("widenstyle stroke hr %08lx\n", hr); return; }
    out("widenstyle");
    hr = g->lpVtbl->Widen(g, width, style, transform, tol, (void *)&ksink);
    out(" hr %08lx\n", hr);
    ID2D1StrokeStyle_Release(style);
}

/* ---------------------------------------------------------------------------------------- */
/* drawing: a WIC bitmap render target */

/* d2target <w> <h>: start a root target on a zeroed 32bppPBGRA WIC bitmap.
 * CreateWicBitmapRenderTarget with the default properties, then BeginDraw -> "target <hr>". */
static void op_target(void) {
    if (scope) { bad = 1; return; }
    long w = num(1), h = num(2);
    if (bad || ntok != 3 || w < 1 || h < 1 || w > 64 || h > 64) { bad = 1; return; }
    drop_target_things();
    if (rt) { ID2D1RenderTarget_EndDraw(rt, NULL, NULL); ID2D1RenderTarget_Release(rt); rt = NULL; }
    if (bmp) { IWICBitmap_Release(bmp); bmp = NULL; }
    if (!wicf) {
        CoInitializeEx(NULL, COINIT_MULTITHREADED);
        if (FAILED(CoCreateInstance(&CLSID_WICImagingFactory, NULL, CLSCTX_INPROC_SERVER, &IID_IWICImagingFactory, (void **)&wicf))) wicf = NULL;
    }
    if (!factory() || !wicf) { out("target none\n"); return; }
    HRESULT hr = IWICImagingFactory_CreateBitmap(wicf, w, h, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad, &bmp);
    if (FAILED(hr)) { bmp = NULL; out("target wic %08lx\n", hr); return; }
    D2D1_RENDER_TARGET_PROPERTIES p = { D2D1_RENDER_TARGET_TYPE_DEFAULT, { DXGI_FORMAT_UNKNOWN, D2D1_ALPHA_MODE_UNKNOWN }, 0, 0, D2D1_RENDER_TARGET_USAGE_NONE, D2D1_FEATURE_LEVEL_DEFAULT };
    hr = ID2D1Factory_CreateWicBitmapRenderTarget(fac, bmp, &p, &rt);
    if (FAILED(hr)) rt = NULL;
    else ID2D1RenderTarget_BeginDraw(rt);
    tw = w; th = h;
    out("target %08lx\n", hr);
}
static int have_rt(void) {
    if (!rt) out("nort\n");
    return rt != NULL;
}
/* d2aa per|aliased: SetAntialiasMode */
static void op_aa(void) {
    int al = is(1, "aliased");
    if (ntok != 2 || (!al && !is(1, "per"))) { bad = 1; return; }
    if (have_rt()) ID2D1RenderTarget_SetAntialiasMode(rt, al ? D2D1_ANTIALIAS_MODE_ALIASED : D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
}
/* d2xform <matrix>: the render target's SetTransform */
static void op_xform(void) {
    D2D1_MATRIX_3X2_F m;
    matrix(1, &m);
    if (bad || ntok != 7) { bad = 1; return; }
    if (have_rt()) ID2D1RenderTarget_SetTransform(rt, &m);
}
/* d2clear <color>: Clear */
static void op_clear(void) {
    D2D1_COLOR_F c = color4(1);
    if (bad || ntok != 5) { bad = 1; return; }
    if (have_rt()) ID2D1RenderTarget_Clear(rt, &c);
}
/* d2fill l t r b <color>: FillRectangle with a solid color brush of that color; d2fillg <g>
 * <color>: FillGeometry (no opacity brush) */
static void op_fill(void) {
    int geo = is(0, "d2fillg");
    D2D1_RECT_F r = { 0, 0, 0, 0 };
    ID2D1Geometry *g = NULL;
    D2D1_COLOR_F c;
    if (geo) { g = get(1); c = color4(2); if (ntok != 6) bad = 1; }
    else { r.left = fl(1); r.top = fl(2); r.right = fl(3); r.bottom = fl(4); c = color4(5); if (ntok != 9) bad = 1; }
    if (bad || !have_rt() || (geo && !g)) return;
    ID2D1SolidColorBrush *b = NULL;
    HRESULT hr = ID2D1RenderTarget_CreateSolidColorBrush(rt, &c, NULL, &b);
    if (FAILED(hr)) { out("brush %08lx\n", hr); return; }
    if (geo) ID2D1RenderTarget_FillGeometry(rt, g, (ID2D1Brush *)b, NULL);
    else ID2D1RenderTarget_FillRectangle(rt, &r, (ID2D1Brush *)b);
    ID2D1SolidColorBrush_Release(b);
}
/* d2fillell <cx cy rx ry> <color>; d2fillrrect <l t r b rx ry> <color>. */
static void op_fillprimitive(void) {
    int ellipse = is(0, "d2fillell");
    D2D1_ELLIPSE e;
    D2D1_ROUNDED_RECT r;
    if (ellipse) e = (D2D1_ELLIPSE){{fl(1), fl(2)}, fl(3), fl(4)};
    else r = (D2D1_ROUNDED_RECT){{fl(1), fl(2), fl(3), fl(4)}, fl(5), fl(6)};
    D2D1_COLOR_F color = color4(ellipse ? 5 : 7);
    if (bad || ntok != (ellipse ? 9 : 11)) { bad = 1; return; }
    if (!have_rt()) return;
    ID2D1SolidColorBrush *brush = NULL;
    HRESULT hr = ID2D1RenderTarget_CreateSolidColorBrush(rt, &color, NULL, &brush);
    if (FAILED(hr)) { out("brush %08lx\n", hr); return; }
    if (ellipse) ID2D1RenderTarget_FillEllipse(rt, &e, (ID2D1Brush *)brush);
    else ID2D1RenderTarget_FillRoundedRectangle(rt, &r, (ID2D1Brush *)brush);
    ID2D1SolidColorBrush_Release(brush);
}

/* d2fillmesh <r g b a> [x0 y0 x1 y1 x2 y2]...: build and fill a triangle mesh. */
static void op_fillmesh(void) {
    D2D1_COLOR_F color = color4(1);
    int count = (ntok - 5) / 6;
    if (bad || ntok < 5 || (ntok - 5) % 6) { bad = 1; return; }
    D2D1_TRIANGLE *triangles = count ? malloc(count * sizeof(*triangles)) : NULL;
    if (count && !triangles) { bad = 1; return; }
    for (int i = 0; i < count; i++) {
        int at = 5 + 6 * i;
        triangles[i] = (D2D1_TRIANGLE){{fl(at), fl(at + 1)}, {fl(at + 2), fl(at + 3)}, {fl(at + 4), fl(at + 5)}};
    }
    if (bad || !have_rt()) { free(triangles); return; }
    ID2D1Mesh *mesh = NULL;
    ID2D1TessellationSink *sink = NULL;
    ID2D1SolidColorBrush *brush = NULL;
    HRESULT hr = ID2D1RenderTarget_CreateMesh(rt, &mesh);
    if (SUCCEEDED(hr)) hr = ID2D1Mesh_Open(mesh, &sink);
    if (SUCCEEDED(hr)) {
        if (count) ID2D1TessellationSink_AddTriangles(sink, triangles, count);
        hr = ID2D1TessellationSink_Close(sink);
    }
    if (SUCCEEDED(hr)) hr = ID2D1RenderTarget_CreateSolidColorBrush(rt, &color, NULL, &brush);
    out("mesh %08lx\n", hr);
    if (SUCCEEDED(hr)) ID2D1RenderTarget_FillMesh(rt, mesh, (ID2D1Brush *)brush);
    if (brush) ID2D1SolidColorBrush_Release(brush);
    if (sink) ID2D1TessellationSink_Release(sink);
    if (mesh) ID2D1Mesh_Release(mesh);
    free(triangles);
}

/* d2brush <r g b a as floats>: CreateSolidColorBrush -> "brush <GetColor> <GetOpacity>" */
static void op_brush(void) {
    D2D1_COLOR_F c = { fl(1), fl(2), fl(3), fl(4) }, g;
    if (bad || ntok != 5) { bad = 1; return; }
    if (!have_rt()) return;
    ID2D1SolidColorBrush *b = NULL;
    HRESULT hr = ID2D1RenderTarget_CreateSolidColorBrush(rt, &c, NULL, &b);
    if (FAILED(hr)) { out("brush %08lx\n", hr); return; }
    /* (GetColor returns a struct: the hidden pointer the Microsoft ABI passes, explicitly) */
    D2D1_COLOR_F *(WINAPI *getc)(ID2D1SolidColorBrush *, D2D1_COLOR_F *) = (void *)b->lpVtbl->GetColor;
    getc(b, &g);
    out("brush"); outf(g.r); outf(g.g); outf(g.b); outf(g.a); outf(ID2D1SolidColorBrush_GetOpacity(b)); out("\n");
    ID2D1SolidColorBrush_Release(b);
}
/* d2read on the root WIC target: EndDraw, read the bitmap's pixels, and BeginDraw again.
 * Reports "end <hr>", "px 0 <w> <h> 32" and
 * each row's bytes (B G R A) */
static void op_read(void) {
    if (scope) { bad = 1; return; }
    if (ntok != 1) { bad = 1; return; }
    if (!have_rt()) return;
    out("end %08lx\n", ID2D1RenderTarget_EndDraw(rt, NULL, NULL));
    unsigned char *px = calloc(tw * th, 4);
    HRESULT hr = IWICBitmap_CopyPixels(bmp, NULL, tw * 4, tw * th * 4, px);
    if (FAILED(hr)) out("copy %08lx\n", hr);
    else {
        out("px 0 %d %d 32\n", tw, th);
        for (int y = 0; y < th; y++) out_hex(px + y * tw * 4, tw * 4);
    }
    free(px);
    ID2D1RenderTarget_BeginDraw(rt);
}

static void out_target_info(ID2D1RenderTarget *target) {
    /* (struct returns: the hidden pointer of the Microsoft ABI, explicitly) */
    D2D1_SIZE_F sz; D2D1_SIZE_U pz; D2D1_PIXEL_FORMAT pf; D2D1_MATRIX_3X2_F m; FLOAT dx, dy; D2D1_TAG t1 = 7, t2 = 7;
    ((D2D1_SIZE_F *(WINAPI *)(ID2D1RenderTarget *, D2D1_SIZE_F *))target->lpVtbl->GetSize)(target, &sz);
    ((D2D1_SIZE_U *(WINAPI *)(ID2D1RenderTarget *, D2D1_SIZE_U *))target->lpVtbl->GetPixelSize)(target, &pz);
    ((D2D1_PIXEL_FORMAT *(WINAPI *)(ID2D1RenderTarget *, D2D1_PIXEL_FORMAT *))target->lpVtbl->GetPixelFormat)(target, &pf);
    ID2D1RenderTarget_GetDpi(target, &dx, &dy);
    ID2D1RenderTarget_GetTransform(target, &m);
    ID2D1RenderTarget_GetTags(target, &t1, &t2);
    out("info size"); outf(sz.width); outf(sz.height);
    out(" px %u %u dpi", pz.width, pz.height); outf(dx); outf(dy);
    out(" max %u fmt %d %d aa %d xform", ID2D1RenderTarget_GetMaximumBitmapSize(target), pf.format, pf.alphaMode, ID2D1RenderTarget_GetAntialiasMode(target));
    outm(&m);
    out(" tags %llu %llu\n", (unsigned long long)t1, (unsigned long long)t2);
}
/* d2info: the target's GetSize, GetPixelSize, GetDpi, GetMaximumBitmapSize, GetPixelFormat,
 * GetAntialiasMode, GetTransform, GetTags -> "info size w h px pw ph dpi x y max m fmt f a aa
 * <mode> xform m6 tags t1 t2" (floats as bits) */
static void op_info(void) {
    if (ntok != 1) { bad = 1; return; }
    if (!have_rt()) return;
    out_target_info(rt);
}
/* d2dpi x y: SetDpi */
static void op_dpi(void) {
    float x = fl(1), y = fl(2);
    if (bad || ntok != 3) { bad = 1; return; }
    if (have_rt()) ID2D1RenderTarget_SetDpi(rt, x, y);
}
/* d2tags a b: SetTags; d2flush: Flush -> "flush <hr> t1 t2" */
static void op_tags(void) {
    long a = num(1), b = num(2);
    if (bad || ntok != 3) { bad = 1; return; }
    if (have_rt()) ID2D1RenderTarget_SetTags(rt, (D2D1_TAG)a, (D2D1_TAG)b);
}
/* d2textaa get|<mode>: GetTextAntialiasMode, after SetTextAntialiasMode when a mode is given */
static void op_textaa(void) {
    int get = is(1, "get");
    long mode = get ? 0 : num(1);
    if (bad || ntok != 2) { bad = 1; return; }
    if (!have_rt()) return;
    if (!get) ID2D1RenderTarget_SetTextAntialiasMode(rt, (D2D1_TEXT_ANTIALIAS_MODE)mode);
    out("textaa %d\n", (int)ID2D1RenderTarget_GetTextAntialiasMode(rt));
}
static void op_flush(void) {
    if (ntok != 1) { bad = 1; return; }
    if (!have_rt()) return;
    D2D1_TAG t1 = 7, t2 = 7;
    HRESULT hr = ID2D1RenderTarget_Flush(rt, &t1, &t2);
    out("flush %08lx %llu %llu\n", hr, (unsigned long long)t1, (unsigned long long)t2);
}
/* d2clip l t r b aliased|per: PushAxisAlignedClip; d2unclip: PopAxisAlignedClip */
static void op_clip(void) {
    if (is(0, "d2unclip")) {
        if (ntok != 1) { bad = 1; return; }
        if (have_rt()) ID2D1RenderTarget_PopAxisAlignedClip(rt);
        return;
    }
    D2D1_RECT_F r = { fl(1), fl(2), fl(3), fl(4) };
    int al = is(5, "aliased");
    if (bad || ntok != 6 || (!al && !is(5, "per"))) { bad = 1; return; }
    if (have_rt()) ID2D1RenderTarget_PushAxisAlignedClip(rt, &r, al ? D2D1_ANTIALIAS_MODE_ALIASED : D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
}
static ID2D1SolidColorBrush *solid(D2D1_COLOR_F c, float opacity);

/* d2layer l t r b <opacity> [<g>] [solid <color> <brush-opacity>]; d2poplayer */
static void op_layer(void) {
    if (is(0, "d2poplayer")) {
        if (ntok != 1) { bad = 1; return; }
        if (have_rt()) ID2D1RenderTarget_PopLayer(rt);
        return;
    }
    D2D1_LAYER_PARAMETERS p;
    memset(&p, 0, sizeof p);
    p.contentBounds.left = fl(1); p.contentBounds.top = fl(2); p.contentBounds.right = fl(3); p.contentBounds.bottom = fl(4);
    p.opacity = fl(5);
    p.maskAntialiasMode = D2D1_ANTIALIAS_MODE_PER_PRIMITIVE;
    p.maskTransform._11 = 1; p.maskTransform._22 = 1;
    p.layerOptions = D2D1_LAYER_OPTIONS_NONE;
    int has_brush = ntok == 12 || ntok == 13;
    int end = ntok - (has_brush ? 6 : 0);
    if (end == 7) p.geometricMask = get(6);
    D2D1_COLOR_F color = {0};
    float opacity = 1;
    if (has_brush) {
        if (!is(end, "solid")) { bad = 1; return; }
        color = color4(end + 1);
        opacity = fl(end + 5);
    }
    if (bad || (end != 6 && end != 7) || (end == 7 && !p.geometricMask)) { bad = 1; return; }
    if (!have_rt()) return;
    if (!layer) {
        HRESULT hr = ID2D1RenderTarget_CreateLayer(rt, NULL, &layer);
        if (FAILED(hr)) { layer = NULL; out("layer %08lx\n", hr); return; }
    }
    ID2D1SolidColorBrush *brush = has_brush ? solid(color, opacity) : NULL;
    if (has_brush && !brush) return;
    p.opacityBrush = (ID2D1Brush *)brush;
    ID2D1RenderTarget_PushLayer(rt, &p, layer);
    if (brush) ID2D1SolidColorBrush_Release(brush);
}
/* d2state save|restore: a drawing state block (created once) */
static void op_state(void) {
    int sv = is(1, "save");
    if (ntok != 2 || (!sv && !is(1, "restore"))) { bad = 1; return; }
    if (!have_rt()) return;
    if (!state) {
        HRESULT hr = ID2D1Factory_CreateDrawingStateBlock(fac, NULL, NULL, &state);
        if (FAILED(hr)) { state = NULL; out("state %08lx\n", hr); return; }
    }
    if (sv) ID2D1RenderTarget_SaveDrawingState(rt, state);
    else ID2D1RenderTarget_RestoreDrawingState(rt, state);
}
static ID2D1SolidColorBrush *solid(D2D1_COLOR_F c, float opacity) {
    D2D1_BRUSH_PROPERTIES bp;
    memset(&bp, 0, sizeof bp);
    bp.opacity = opacity; bp.transform._11 = 1; bp.transform._22 = 1;
    ID2D1SolidColorBrush *b = NULL;
    HRESULT hr = ID2D1RenderTarget_CreateSolidColorBrush(rt, &c, &bp, &b);
    if (FAILED(hr)) { out("brush %08lx\n", hr); return NULL; }
    return b;
}
/* d2fillo l t r b <color> <opacity>: FillRectangle with a solid brush of that opacity */
static void op_fillo(void) {
    D2D1_RECT_F r = { fl(1), fl(2), fl(3), fl(4) };
    D2D1_COLOR_F c = color4(5);
    float o = fl(9);
    if (bad || ntok != 10) { bad = 1; return; }
    if (!have_rt()) return;
    ID2D1SolidColorBrush *b = solid(c, o);
    if (!b) return;
    ID2D1RenderTarget_FillRectangle(rt, &r, (ID2D1Brush *)b);
    ID2D1SolidColorBrush_Release(b);
}
static int extend(int i) {
    if (is(i, "clamp")) return D2D1_EXTEND_MODE_CLAMP;
    if (is(i, "wrap")) return D2D1_EXTEND_MODE_WRAP;
    if (is(i, "mirror")) return D2D1_EXTEND_MODE_MIRROR;
    bad = 1;
    return 0;
}
/* d2grad l t r b lin|rad 22|10 clamp|wrap|mirror <x0 y0 x1 y1 | cx cy ox oy rx ry> <n> {<pos>
 * <color>}*n [<opacity> <m11 m12 m21 m22 dx dy>]: a stop collection and a gradient brush.
 * d2gradg <geometry> uses the same brush arguments with FillGeometry.
 * A failed creation prints "grad <hr>". */
static void op_grad(void) {
    int geo = is(0, "d2gradg");
    int first = geo ? 2 : 5;
    int index = 0;
    D2D1_RECT_F r = { 0, 0, 0, 0 };
    if (geo) index = slot(1);
    else { r.left = fl(1); r.top = fl(2); r.right = fl(3); r.bottom = fl(4); }
    int lin = is(first, "lin");
    if (!lin && !is(first, "rad")) bad = 1;
    int gamma = is(first + 1, "22") ? D2D1_GAMMA_2_2 : is(first + 1, "10") ? D2D1_GAMMA_1_0 : (bad = 1, 0);
    int ext = extend(first + 2);
    int at = first + (lin ? 7 : 9);
    float g[6];
    for (int i = 0; i < (lin ? 4 : 6); i++) g[i] = fl(first + 3 + i);
    long n = num(at);
    if (bad || n < 0 || n > 12 || (ntok != at + 1 + 5 * n && ntok != at + 8 + 5 * n)) {
        bad = 1; return;
    }
    int tail = at + 1 + 5 * n;
    D2D1_BRUSH_PROPERTIES brush;
    const D2D1_BRUSH_PROPERTIES *props = NULL;
    if (ntok == tail + 7) {
        brush.opacity = fl(tail);
        const D2D1_MATRIX_3X2_F m = { { { fl(tail + 1), fl(tail + 2), fl(tail + 3), fl(tail + 4), fl(tail + 5), fl(tail + 6) } } };
        brush.transform = m;
        props = &brush;
    }
    D2D1_GRADIENT_STOP st[12];
    for (int i = 0; i < n; i++) { st[i].position = fl(at + 1 + 5 * i); st[i].color = color4(at + 2 + 5 * i); }
    if (bad) return;
    if (!have_rt()) return;
    ID2D1Geometry *geometry = geo ? geom[index] : NULL;
    if (geo && !geometry) { out("nogeom\n"); return; }
    ID2D1GradientStopCollection *c = NULL;
    HRESULT hr = rt->lpVtbl->CreateGradientStopCollection(rt, st, n, gamma, ext, &c);
    if (FAILED(hr)) { out("grad %08lx\n", hr); return; }
    ID2D1Brush *b = NULL;
    if (lin) {
        D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES lp = { { g[0], g[1] }, { g[2], g[3] } };
        hr = ID2D1RenderTarget_CreateLinearGradientBrush(rt, &lp, props, c, (ID2D1LinearGradientBrush **)&b);
    } else {
        D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES rp = { { g[0], g[1] }, { g[2], g[3] }, g[4], g[5] };
        hr = ID2D1RenderTarget_CreateRadialGradientBrush(rt, &rp, props, c, (ID2D1RadialGradientBrush **)&b);
    }
    ID2D1GradientStopCollection_Release(c);
    if (FAILED(hr)) { out("grad %08lx\n", hr); return; }
    if (geo) ID2D1RenderTarget_FillGeometry(rt, geometry, b, NULL);
    else ID2D1RenderTarget_FillRectangle(rt, &r, b);
    ID2D1Brush_Release(b);
}
static int hexval(char c) { return c >= '0' && c <= '9' ? c - '0' : c >= 'a' && c <= 'f' ? c - 'a' + 10 : -1; }
static int bitmap_bytes(unsigned char *px, const char *hex, size_t len) {
    for (size_t k = 0; k < len; k++) {
        int a = hexval(hex[2 * k]), b = hexval(hex[2 * k + 1]);
        if (a < 0 || b < 0) return 0;
        px[k] = (unsigned char)(a * 16 + b);
    }
    return 1;
}
/* d2bmp <slot> <w> <h> [a8] [alpha mode] [dpi x y] <hex>: CreateBitmap.
 * BGRA, premultiplied alpha and 96 DPI are the defaults.
 * A pair of zero DPI values passes the render target's current DPI through CreateBitmap. */
/* d2bmpwic <slot> <w> <h> [a8|bgr|straight-bgra] [nullprops|[format mode] [alpha mode]]
 *          [wicdpi x y] [dpi x y] <hex>: CreateBitmapFromWicBitmap.
 * The default WIC source is 32bpp PBGRA. Format modes are bgra, a8 and unknown.
 * With properties, the default DXGI format matches the source, alpha defaults to unknown,
 * and the two DPI values default to zero. nullprops omits the entire properties structure. */
static void op_bmp(void) {
    int from_wic = is(0, "d2bmpwic");
    long i = num(1), w = num(2), h = num(3);
    int alpha_only = is(4, "a8");
    int data = 4 + alpha_only;
    const GUID *wic_format = NULL;
    if (from_wic) {
        if (alpha_only) wic_format = &GUID_WICPixelFormat8bppAlpha;
        else if (is(data, "bgr")) { wic_format = &GUID_WICPixelFormat32bppBGR; data++; }
        else if (is(data, "straight-bgra")) { wic_format = &GUID_WICPixelFormat32bppBGRA; data++; }
        else wic_format = &GUID_WICPixelFormat32bppPBGRA;
    }
    DXGI_FORMAT format = alpha_only ? DXGI_FORMAT_A8_UNORM : DXGI_FORMAT_B8G8R8A8_UNORM;
    int no_props = from_wic && is(data, "nullprops");
    if (no_props) data++;
    else if (from_wic && is(data, "format")) {
        if (is(data + 1, "bgra")) format = DXGI_FORMAT_B8G8R8A8_UNORM;
        else if (is(data + 1, "a8")) format = DXGI_FORMAT_A8_UNORM;
        else if (is(data + 1, "unknown")) format = DXGI_FORMAT_UNKNOWN;
        else { bad = 1; return; }
        data += 2;
    }
    D2D1_ALPHA_MODE alpha = from_wic ? D2D1_ALPHA_MODE_UNKNOWN : D2D1_ALPHA_MODE_PREMULTIPLIED;
    if (!no_props && is(data, "alpha")) {
        if (is(data + 1, "premul")) alpha = D2D1_ALPHA_MODE_PREMULTIPLIED;
        else if (is(data + 1, "straight")) alpha = D2D1_ALPHA_MODE_STRAIGHT;
        else if (is(data + 1, "ignore")) alpha = D2D1_ALPHA_MODE_IGNORE;
        else if (is(data + 1, "unknown")) alpha = D2D1_ALPHA_MODE_UNKNOWN;
        else { bad = 1; return; }
        data += 2;
    }
    double source_x = 96, source_y = 96;
    int set_source_dpi = from_wic && is(data, "wicdpi");
    if (set_source_dpi) {
        source_x = fl(data + 1);
        source_y = fl(data + 2);
        data += 3;
    }
    FLOAT dpi_x = from_wic ? 0 : 96, dpi_y = dpi_x;
    if (!no_props && is(data, "dpi")) {
        dpi_x = fl(data + 1);
        dpi_y = fl(data + 2);
        data += 3;
    }
    long bytes_per_pixel = alpha_only ? 1 : 4;
    if (bad || ntok != data + 1 || i < 0 || i >= BMPS || w < 1 || h < 1 || w > 16 || h > 16
            || (long)strlen(tok[data]) != 2 * w * h * bytes_per_pixel) { bad = 1; return; }
    unsigned char px[16 * 16 * 4];
    if (!bitmap_bytes(px, tok[data], w * h * bytes_per_pixel)) { bad = 1; return; }
    if (!have_rt()) return;
    if (bm[i]) { ID2D1Bitmap_Release(bm[i]); bm[i] = NULL; }
    D2D1_SIZE_U sz = { (UINT32)w, (UINT32)h };
    D2D1_BITMAP_PROPERTIES bp = { { format, alpha }, dpi_x, dpi_y };
    HRESULT hr;
    if (from_wic) {
        IWICBitmap *source = NULL;
        hr = IWICImagingFactory_CreateBitmapFromMemory(wicf, w, h, wic_format,
            w * bytes_per_pixel, w * h * bytes_per_pixel, px, &source);
        if (SUCCEEDED(hr)) {
            if (set_source_dpi) IWICBitmap_SetResolution(source, source_x, source_y);
            hr = ID2D1RenderTarget_CreateBitmapFromWicBitmap(rt, (IWICBitmapSource *)source,
                no_props ? NULL : &bp, &bm[i]);
            IWICBitmap_Release(source);
        }
    } else {
        hr = ID2D1RenderTarget_CreateBitmap(rt, sz, px, w * bytes_per_pixel, &bp, &bm[i]);
    }
    if (FAILED(hr)) bm[i] = NULL;
    out("bmp %08lx\n", hr);
}
/* d2bmpinfo <slot>: query the stored DPI, DIP size, pixel size and pixel format. */
static void op_bmpinfo(void) {
    long slot = num(1);
    if (bad || ntok != 2 || slot < 0 || slot >= BMPS) { bad = 1; return; }
    if (!have_rt()) return;
    ID2D1Bitmap *bitmap = bm[slot];
    if (!bitmap) { out("nobmp\n"); return; }
    D2D1_SIZE_F size;
    D2D1_SIZE_U pixels;
    D2D1_PIXEL_FORMAT format;
    FLOAT x, y;
    ((D2D1_SIZE_F *(WINAPI *)(ID2D1Bitmap *, D2D1_SIZE_F *))bitmap->lpVtbl->GetSize)(bitmap, &size);
    ((D2D1_SIZE_U *(WINAPI *)(ID2D1Bitmap *, D2D1_SIZE_U *))bitmap->lpVtbl->GetPixelSize)(bitmap, &pixels);
    ((D2D1_PIXEL_FORMAT *(WINAPI *)(ID2D1Bitmap *, D2D1_PIXEL_FORMAT *))bitmap->lpVtbl->GetPixelFormat)(bitmap, &format);
    ID2D1Bitmap_GetDpi(bitmap, &x, &y);
    out("bmpinfo size"); outf(size.width); outf(size.height);
    out(" px %u %u dpi", pixels.width, pixels.height); outf(x); outf(y);
    out(" fmt %d %d\n", format.format, format.alphaMode);
}
/* d2compatible <DIP width height|null> <pixel width height|null>
 *              <bgra|a8|unknown|null> <premul|straight|ignore|unknown> <none|gdi>
 * Creates a compatible target, reports its settings and queries its backing bitmap's DPI.
 * d2compatbegin takes the same arguments, then switches drawing to the child target. */
static void op_compatible(void) {
    int at = 1;
    D2D1_SIZE_F dip, *desired_dip = NULL;
    D2D1_SIZE_U px, *desired_px = NULL;
    if (is(at, "null")) at++;
    else {
        dip.width = fl(at++);
        dip.height = fl(at++);
        desired_dip = &dip;
    }
    if (is(at, "null")) at++;
    else {
        px.width = (UINT32)num(at++);
        px.height = (UINT32)num(at++);
        desired_px = &px;
    }
    D2D1_PIXEL_FORMAT format = { DXGI_FORMAT_UNKNOWN, D2D1_ALPHA_MODE_UNKNOWN };
    const D2D1_PIXEL_FORMAT *desired_format = &format;
    if (is(at, "null")) desired_format = NULL;
    else if (is(at, "bgra")) format.format = DXGI_FORMAT_B8G8R8A8_UNORM;
    else if (is(at, "a8")) format.format = DXGI_FORMAT_A8_UNORM;
    else if (!is(at, "unknown")) bad = 1;
    at++;
    if (is(at, "premul")) format.alphaMode = D2D1_ALPHA_MODE_PREMULTIPLIED;
    else if (is(at, "straight")) format.alphaMode = D2D1_ALPHA_MODE_STRAIGHT;
    else if (is(at, "ignore")) format.alphaMode = D2D1_ALPHA_MODE_IGNORE;
    else if (!is(at, "unknown")) bad = 1;
    at++;
    int gdi = is(at, "gdi");
    if ((!gdi && !is(at, "none")) || ntok != at + 1 || bad) { bad = 1; return; }
    if (!have_rt()) return;
    ID2D1BitmapRenderTarget *target = NULL;
    HRESULT hr = ID2D1RenderTarget_CreateCompatibleRenderTarget(rt, desired_dip, desired_px, desired_format,
        gdi ? D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_GDI_COMPATIBLE : D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE,
        &target);
    out("compatible %08lx\n", hr);
    if (SUCCEEDED(hr)) {
        if (is(0, "d2compatbegin")) {
            struct compatible_scope *started = malloc(sizeof *started);
            if (!started) {
                ID2D1BitmapRenderTarget_Release(target);
                bad = 1;
                return;
            }
            started->parent = rt;
            started->child = target;
            memcpy(started->bitmaps, bm, sizeof bm);
            started->state = state;
            started->layer = layer;
            started->outer = scope;
            scope = started;
            rt = (ID2D1RenderTarget *)target;
            memset(bm, 0, sizeof bm);
            state = NULL;
            layer = NULL;
            ID2D1RenderTarget_BeginDraw(rt);
            return;
        }
        out_target_info((ID2D1RenderTarget *)target);
        ID2D1Bitmap *bitmap = NULL;
        HRESULT b = ID2D1BitmapRenderTarget_GetBitmap(target, &bitmap);
        out("compatbmp %08lx", b);
        if (SUCCEEDED(b)) {
            FLOAT x, y;
            ID2D1Bitmap_GetDpi(bitmap, &x, &y);
            outf(x); outf(y);
            ID2D1Bitmap_Release(bitmap);
        }
        out("\n");
        ID2D1BitmapRenderTarget_Release(target);
    }
}
/* d2compatend <slot|null>: EndDraw and return to the parent. On success, GetBitmap can
 * replace a parent slot. A null slot discards the child without querying the bitmap. */
static void op_compatible_end(void) {
    long slot = is(1, "null") ? -1 : num(1);
    if (bad || ntok != 2 || slot >= BMPS || (slot < 0 && !is(1, "null"))) { bad = 1; return; }
    if (!scope) { out("nocompat\n"); return; }
    D2D1_TAG tag1 = 0, tag2 = 0;
    HRESULT hr = ID2D1RenderTarget_EndDraw(rt, &tag1, &tag2);
    out("compatend %08lx %llu %llu\n", hr, (unsigned long long)tag1, (unsigned long long)tag2);
    ID2D1Bitmap *image = NULL;
    if (SUCCEEDED(hr) && slot >= 0) {
        hr = ID2D1BitmapRenderTarget_GetBitmap(scope->child, &image);
        out("compatexport %08lx\n", hr);
    }
    restore_parent();
    if (SUCCEEDED(hr) && image) {
        if (bm[slot]) ID2D1Bitmap_Release(bm[slot]);
        bm[slot] = image;
    }
}

/* d2bmpcopy <dst> <src> <x y|null> <l t r b|null> -> "bmpcopy <hr>" */
/* d2bmprt <slot> <x y|null> <l t r b|null>: copy pixels from the current render target. */
static void op_bmpcopy(void) {
    int from_target = is(0, "d2bmprt");
    long dst = num(1), src = from_target ? 0 : num(2);
    D2D1_POINT_2U point;
    D2D1_RECT_U rect;
    const D2D1_POINT_2U *d = NULL;
    const D2D1_RECT_U *s = NULL;
    int at = from_target ? 2 : 3;
    if (is(at, "null")) at++;
    else {
        point.x = (UINT32)num(at);
        point.y = (UINT32)num(at + 1);
        d = &point;
        at += 2;
    }
    if (is(at, "null")) at++;
    else {
        rect.left = (UINT32)num(at);
        rect.top = (UINT32)num(at + 1);
        rect.right = (UINT32)num(at + 2);
        rect.bottom = (UINT32)num(at + 3);
        s = &rect;
        at += 4;
    }
    if (bad || ntok != at || dst < 0 || dst >= BMPS || src < 0 || src >= BMPS) { bad = 1; return; }
    if (!have_rt()) return;
    if (!bm[dst] || (!from_target && !bm[src])) { out("nobmp\n"); return; }
    if (from_target) out("bmprt %08lx\n", ID2D1Bitmap_CopyFromRenderTarget(bm[dst], d, rt, s));
    else out("bmpcopy %08lx\n", ID2D1Bitmap_CopyFromBitmap(bm[dst], d, bm[src], s));
}
/* d2bmpmem <slot> <l t r b|null> <pitch> <hex> -> "bmpmem <hr>" */
static void op_bmpmem(void) {
    long slot = num(1);
    int whole = is(2, "null"), at = whole ? 3 : 6;
    D2D1_RECT_U rect;
    if (!whole) {
        rect.left = (UINT32)num(2);
        rect.top = (UINT32)num(3);
        rect.right = (UINT32)num(4);
        rect.bottom = (UINT32)num(5);
    }
    UINT32 pitch = (UINT32)num(at);
    if (bad || ntok != at + 2 || slot < 0 || slot >= BMPS) { bad = 1; return; }
    const char *hex = tok[at + 1];
    size_t n = strlen(hex);
    if (n & 1) { bad = 1; return; }
    if (!have_rt()) return;
    if (!bm[slot]) { out("nobmp\n"); return; }
    ID2D1Bitmap *bitmap = bm[slot];
    D2D1_SIZE_U size;
    D2D1_PIXEL_FORMAT format;
    ((D2D1_SIZE_U *(WINAPI *)(ID2D1Bitmap *, D2D1_SIZE_U *))bitmap->lpVtbl->GetPixelSize)(bitmap, &size);
    ((D2D1_PIXEL_FORMAT *(WINAPI *)(ID2D1Bitmap *, D2D1_PIXEL_FORMAT *))bitmap->lpVtbl->GetPixelFormat)(bitmap, &format);
    if (whole) rect = (D2D1_RECT_U){ 0, 0, size.width, size.height };
    if (rect.left >= rect.right || rect.top >= rect.bottom || rect.right > size.width || rect.bottom > size.height) {
        bad = 1; return;
    }
    UINT32 row_bytes = (rect.right - rect.left) * (format.format == DXGI_FORMAT_A8_UNORM ? 1 : 4);
    UINT64 need = (UINT64)(rect.bottom - rect.top - 1) * pitch + row_bytes;
    if (need > n / 2) { bad = 1; return; }
    unsigned char *px = malloc(n / 2);
    if (!px) { bad = 1; return; }
    if (!bitmap_bytes(px, hex, n / 2)) { free(px); bad = 1; return; }
    out("bmpmem %08lx\n", ID2D1Bitmap_CopyFromMemory(bitmap, whole ? NULL : &rect, px, pitch));
    free(px);
}
static int interp(int i) {
    if (is(i, "nearest")) return D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR;
    if (is(i, "linear")) return D2D1_BITMAP_INTERPOLATION_MODE_LINEAR;
    bad = 1;
    return 0;
}
/* d2drawbmp <slot> <l t r b| null> <opacity> nearest|linear [sl st sr sb]: DrawBitmap */
static void op_drawbmp(void) {
    long i = num(1);
    int default_dest = is(2, "null");
    int opacity = default_dest ? 3 : 6;
    int source = opacity + 2;
    D2D1_RECT_F d = { 0, 0, 0, 0 }, sr = { 0, 0, 0, 0 };
    if (!default_dest) {
        d.left = fl(2); d.top = fl(3); d.right = fl(4); d.bottom = fl(5);
    }
    float o = fl(opacity);
    int m = interp(opacity + 1);
    if (ntok == source + 4) {
        sr.left = fl(source); sr.top = fl(source + 1); sr.right = fl(source + 2); sr.bottom = fl(source + 3);
    }
    if (bad || (ntok != source && ntok != source + 4) || i < 0 || i >= BMPS) { bad = 1; return; }
    if (!have_rt() || !bm[i]) return;
    ID2D1RenderTarget_DrawBitmap(rt, bm[i], default_dest ? NULL : &d, o, m, ntok == source + 4 ? &sr : NULL);
}
/* d2opacitymask <slot> graphics|natural|gdi <color> <l t r b|null> <sl st sr sb|null> */
static void op_opacitymask(void) {
    long i = num(1);
    int content;
    if (is(2, "graphics")) content = D2D1_OPACITY_MASK_CONTENT_GRAPHICS;
    else if (is(2, "natural")) content = D2D1_OPACITY_MASK_CONTENT_TEXT_NATURAL;
    else if (is(2, "gdi")) content = D2D1_OPACITY_MASK_CONTENT_TEXT_GDI_COMPATIBLE;
    else { bad = 1; return; }
    D2D1_COLOR_F color = color4(3);
    int at = 7;
    D2D1_RECT_F dest, src;
    const D2D1_RECT_F *d = NULL, *s = NULL;
    if (is(at, "null")) at++;
    else {
        dest = (D2D1_RECT_F){ fl(at), fl(at + 1), fl(at + 2), fl(at + 3) };
        d = &dest;
        at += 4;
    }
    if (is(at, "null")) at++;
    else {
        src = (D2D1_RECT_F){ fl(at), fl(at + 1), fl(at + 2), fl(at + 3) };
        s = &src;
        at += 4;
    }
    if (bad || ntok != at || i < 0 || i >= BMPS) { bad = 1; return; }
    if (!have_rt() || !bm[i]) return;
    ID2D1SolidColorBrush *brush = solid(color, 1);
    if (!brush) return;
    ID2D1RenderTarget_FillOpacityMask(rt, bm[i], (ID2D1Brush *)brush, content, d, s);
    ID2D1SolidColorBrush_Release(brush);
}
/* d2bbrush <slot> l t r b clamp|wrap|mirror clamp|wrap|mirror nearest|linear [<matrix>]: a bitmap
 * brush (that brush transform) filling the rectangle */
static void op_bbrush(void) {
    long i = num(1);
    D2D1_RECT_F r = { fl(2), fl(3), fl(4), fl(5) };
    D2D1_BITMAP_BRUSH_PROPERTIES p = { extend(6), extend(7), interp(8) };
    D2D1_BRUSH_PROPERTIES b;
    memset(&b, 0, sizeof b);
    b.opacity = 1; b.transform._11 = 1; b.transform._22 = 1;
    if (ntok == 15) matrix(9, &b.transform);
    if (bad || (ntok != 9 && ntok != 15) || i < 0 || i >= BMPS) { bad = 1; return; }
    if (!have_rt() || !bm[i]) return;
    ID2D1BitmapBrush *br = NULL;
    HRESULT hr = rt->lpVtbl->CreateBitmapBrush(rt, bm[i], &p, &b, &br);
    if (FAILED(hr)) { out("bbrush %08lx\n", hr); return; }
    ID2D1RenderTarget_FillRectangle(rt, &r, (ID2D1Brush *)br);
    ID2D1BitmapBrush_Release(br);
}
/* d2line x0 y0 x1 y1 <width> <color>: DrawLine; d2drawrect l t r b <width> <color>:
 * DrawRectangle; d2drawg <g> <width> <color>: DrawGeometry.
 * d2drawgstyle adds d2stroke's seven properties and optional dashes <length>...
 * d2drawrect, d2drawell and d2drawrrect accept the same properties after a style marker. */
static void op_draw(void) {
    int style_at = is(0, "d2drawgstyle") ? 7 : 0;
    int line = is(0, "d2line"), g = style_at || is(0, "d2drawg");
    int ellipse = is(0, "d2drawell"), rounded = is(0, "d2drawrrect");
    ID2D1StrokeStyle *style = NULL;
    ID2D1Geometry *ge = NULL;
    D2D1_COLOR_F c;
    float v[6], width;
    if (g) {
        ge = get(1); width = fl(2); c = color4(3);
        if (!style_at && ntok != 7) bad = 1;
    }
    else {
        int count = rounded ? 6 : 4;
        for (int k = 0; k < count; k++) v[k] = fl(1 + k);
        width = fl(1 + count);
        c = color4(2 + count);
        if (ntok != 6 + count) {
            if (!line && is(6 + count, "style")) style_at = 7 + count;
            else bad = 1;
        }
    }
    int dash_at = style_at + 7;
    if (style_at) {
        if (ntok < dash_at) bad = 1;
        if (ntok > dash_at) {
            if (!is(dash_at, "dashes") || ntok == dash_at + 1) bad = 1;
            dash_at++;
        }
    }
    if (bad || !have_rt() || (g && !ge)) return;
    if (style_at) {
        HRESULT hr = create_stroke_style(style_at, dash_at, &style);
        if (bad) return;
        if (FAILED(hr) || !style) { out("%s stroke hr %08lx\n", tok[0] + 2, hr); return; }
    }
    ID2D1SolidColorBrush *b = solid(c, 1);
    if (!b) {
        if (style) ID2D1StrokeStyle_Release(style);
        return;
    }
    if (line) { D2D1_POINT_2F p0 = { v[0], v[1] }, p1 = { v[2], v[3] }; ID2D1RenderTarget_DrawLine(rt, p0, p1, (ID2D1Brush *)b, width, NULL); }
    else if (g) ID2D1RenderTarget_DrawGeometry(rt, ge, (ID2D1Brush *)b, width, style);
    else if (ellipse) {
        D2D1_ELLIPSE e = { { v[0], v[1] }, v[2], v[3] };
        ID2D1RenderTarget_DrawEllipse(rt, &e, (ID2D1Brush *)b, width, style);
    } else if (rounded) {
        D2D1_ROUNDED_RECT r = { { v[0], v[1], v[2], v[3] }, v[4], v[5] };
        ID2D1RenderTarget_DrawRoundedRectangle(rt, &r, (ID2D1Brush *)b, width, style);
    }
    else { D2D1_RECT_F r = { v[0], v[1], v[2], v[3] }; ID2D1RenderTarget_DrawRectangle(rt, &r, (ID2D1Brush *)b, width, style); }
    ID2D1SolidColorBrush_Release(b);
    if (style) ID2D1StrokeStyle_Release(style);
}

static const struct kz_op d2d_ops[] = {
    { "d2rot", op_rot }, { "d2skew", op_skew }, { "d2inv", op_inv },
    { "d2sincos", op_sincos }, { "d2tan", op_tan }, { "d2vec3", op_vec3 }, { "d2cs", op_cs },
    { "d2stroke", op_stroke },
    { "d2rect", op_rect }, { "d2ell", op_ell }, { "d2rrect", op_rrect }, { "d2xf", op_xf }, { "d2path", op_path },
    { "d2sink", op_sink }, { "d2bounds", op_bounds }, { "d2in", op_in }, { "d2area", op_area }, { "d2len", op_area },
    { "d2cmp", op_cmp }, { "d2count", op_count },
    { "d2simp", op_simp }, { "d2outline", op_simp }, { "d2widen", op_simp }, { "d2widenstyle", op_widenstyle },
    { "d2combine", op_simp }, { "d2tess", op_simp },
    { "d2target", op_target }, { "d2aa", op_aa }, { "d2xform", op_xform }, { "d2clear", op_clear },
    { "d2fill", op_fill }, { "d2fillg", op_fill }, { "d2brush", op_brush }, { "d2read", op_read },
    { "d2info", op_info }, { "d2dpi", op_dpi }, { "d2tags", op_tags }, { "d2flush", op_flush }, { "d2textaa", op_textaa },
    { "d2clip", op_clip }, { "d2unclip", op_clip }, { "d2layer", op_layer }, { "d2poplayer", op_layer },
    { "d2state", op_state }, { "d2fillo", op_fillo }, { "d2grad", op_grad }, { "d2gradg", op_grad }, { "d2bmp", op_bmp }, { "d2bmpwic", op_bmp }, { "d2bmpinfo", op_bmpinfo }, { "d2compatible", op_compatible }, { "d2compatbegin", op_compatible }, { "d2compatend", op_compatible_end },
    { "d2fillell", op_fillprimitive }, { "d2fillrrect", op_fillprimitive },
    { "d2fillmesh", op_fillmesh }, { "d2opacitymask", op_opacitymask }, { "d2bmpcopy", op_bmpcopy }, { "d2bmprt", op_bmpcopy }, { "d2bmpmem", op_bmpmem },
    { "d2drawbmp", op_drawbmp }, { "d2bbrush", op_bbrush }, { "d2line", op_draw }, { "d2drawrect", op_draw },
    { "d2drawg", op_draw }, { "d2drawgstyle", op_draw },
    { "d2drawell", op_draw }, { "d2drawrrect", op_draw },
    { 0 },
};
const struct kz_api d2d_api = { "d2d", d2d_ops, d2d_reset };
