/* 道の点の読み出し・変換・平らにする関数と、整数の範囲の問い合わせの結果を書く。 */
#include "gdiplus.h"
typedef unsigned char BYTE;
IMPORT DWORD WINAPI GdipCreatePath(int fill, GPOBJ *made);
IMPORT DWORD WINAPI GdipAddPathLine(GPOBJ p, REAL a, REAL b, REAL c, REAL d);
IMPORT DWORD WINAPI GdipAddPathRectangle(GPOBJ p, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipAddPathEllipse(GPOBJ p, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipAddPathBezier(GPOBJ p, REAL a, REAL b, REAL c, REAL d, REAL e, REAL f, REAL g, REAL h);
IMPORT DWORD WINAPI GdipStartPathFigure(GPOBJ p);
IMPORT DWORD WINAPI GdipClosePathFigure(GPOBJ p);
IMPORT DWORD WINAPI GdipGetPointCount(GPOBJ p, int *count);
IMPORT DWORD WINAPI GdipGetPathPoints(GPOBJ p, DWORD *points, int count);
IMPORT DWORD WINAPI GdipGetPathTypes(GPOBJ p, BYTE *types, int count);
IMPORT DWORD WINAPI GdipGetPathData(GPOBJ p, void *data);
IMPORT DWORD WINAPI GdipGetPathPointsI(GPOBJ p, int *points, int count);
IMPORT DWORD WINAPI GdipFlattenPath(GPOBJ p, GPOBJ matrix, REAL flatness);
IMPORT DWORD WINAPI GdipTransformPath(GPOBJ p, GPOBJ matrix);
IMPORT DWORD WINAPI GdipGetPathWorldBounds(GPOBJ p, DWORD *rect, GPOBJ matrix, GPOBJ pen);
IMPORT DWORD WINAPI GdipGetPathWorldBoundsI(GPOBJ p, int *rect, GPOBJ matrix, GPOBJ pen);
IMPORT DWORD WINAPI GdipCreateMatrix2(REAL a, REAL b, REAL c, REAL d, REAL e, REAL f, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFromHDC(void *dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipSetClipRect(GPOBJ g, REAL x, REAL y, REAL w, REAL h, int mode);
IMPORT DWORD WINAPI GdipGetClipBoundsI(GPOBJ g, int *rect);
IMPORT DWORD WINAPI GdipGetVisibleClipBoundsI(GPOBJ g, int *rect);
IMPORT void *WINAPI CreateCompatibleDC(void *dc);
int _fltused = 1;
IMPORT void *WINAPI CreateDIBSection(void *dc, const void *info, DWORD usage, void **bits, void *section, DWORD offset);
IMPORT void *WINAPI SelectObject(void *dc, void *object);
IMPORT DWORD WINAPI GdipGetClipBounds(GPOBJ g, DWORD *rect);
IMPORT DWORD WINAPI GdipGetVisibleClipBounds(GPOBJ g, DWORD *rect);
static void hexes(const char *name, DWORD s, const DWORD *v) {
    int i;
    say(name); say(" "); say_dec(s);
    for (i = 0; i < 4; i++) { say(" "); say_hex(v[i]); }
    end_line();
}
static void *surface(void) {
    DWORD info[11];
    void *bits, *dc = CreateCompatibleDC(0);
    int i;
    for (i = 0; i < 11; i++) info[i] = 0;
    info[0] = 40; info[1] = 32; info[2] = (DWORD)-24; info[3] = 1 | 32 << 16;
    SelectObject(dc, CreateDIBSection(0, info, 0, &bits, 0, 0));
    return dc;
}
static DWORD bits(float f) { union { float f; DWORD d; } u; u.f = f; return u.d; }
static DWORD pts[800];
static BYTE types[400];
static void status(const char *name, DWORD s) { say(name); say(" "); say_dec(s); end_line(); }
static void ints(const char *name, DWORD s, const int *v, int n) {
    int i;
    say(name); say(" "); say_dec(s);
    for (i = 0; i < n; i++) { say(" "); say_dec((DWORD)v[i]); }
    end_line();
}
static void dump(GPOBJ p) {
    int n = 0, i;
    DWORD s = GdipGetPointCount(p, &n);
    say("count "); say_dec(s); say(" "); say_dec((DWORD)n); end_line();
    if (n <= 0 || n > 400) return;
    GdipGetPathPoints(p, pts, n); GdipGetPathTypes(p, types, n);
    for (i = 0; i < n; i++) { say_hex(pts[2 * i]); say(" "); say_hex(pts[2 * i + 1]); say(" "); say_dec(types[i]); end_line(); }
}
static GPOBJ shape(int k) {
    GPOBJ p = 0;
    GdipCreatePath(0, &p);
    if (k == 1) {
        GdipAddPathLine(p, bits(1.5f), bits(2.5f), bits(-3.5f), bits(-4.5f));
        GdipAddPathLine(p, bits(10.25f), bits(0.75f), bits(100000.5f), bits(-100000.5f));
    } else if (k == 2) {
        GdipAddPathRectangle(p, bits(1), bits(2), bits(30), bits(20));
        GdipAddPathEllipse(p, bits(3), bits(4), bits(40), bits(15));
    } else if (k == 3) {
        GdipAddPathBezier(p, bits(0), bits(0), bits(10), bits(60), bits(50), bits(-30), bits(64), bits(32));
        GdipClosePathFigure(p);
        GdipAddPathLine(p, bits(5), bits(5), bits(9), bits(9));
    }
    else if (k == 4) {
        GdipAddPathLine(p, bits(0.1f), bits(0.33f), bits(7.77f), bits(1.03f));
        GdipAddPathLine(p, bits(2.2f), bits(3.9f), bits(-2.03f), bits(-1.01f));
        GdipClosePathFigure(p);
    }
    return p;
}
static void queries(GPOBJ p, GPOBJ matrix) {
    DWORD r[4];
    int q[4], i;
    DWORD s = GdipGetPathWorldBounds(p, r, matrix, 0);
    say("bounds "); say_dec(s);
    for (i = 0; i < 4; i++) { say(" "); say_hex(r[i]); }
    end_line();
    s = GdipGetPathWorldBoundsI(p, q, matrix, 0); ints("boundsi", s, q, 4);
}
void entry(void) {
    DWORD token = gp_start();
    int i, k, n, q[800];
    GPOBJ p, m = 0, g = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateMatrix2(bits(2), bits(0.5f), bits(-0.25f), bits(1.5f), bits(3.5f), bits(-2.5f), &m);
    for (k = 0; k < 5; k++) {
        say("shape "); say_dec((DWORD)k); end_line();
        p = shape(k);
        queries(p, 0);
        queries(p, m);
        n = 0; GdipGetPointCount(p, &n);
        {
            struct { int count; DWORD *points; BYTE *types; } data;
            data.count = n; data.points = pts; data.types = types;
            for (i = 0; i < 800; i++) pts[i] = 0xcccccccc;
            status("data", GdipGetPathData(p, &data));
            say_dec((DWORD)data.count); say(" "); say_hex(pts[0]); say(" "); say_hex(pts[1]); say(" "); say_dec(types[0]); end_line();
            data.count = n + 2; status("data more", GdipGetPathData(p, &data)); say_dec((DWORD)data.count); end_line();
            data.count = n - 1; status("data less", GdipGetPathData(p, &data)); say_dec((DWORD)data.count); end_line();
            data.count = 0; status("data zero", GdipGetPathData(p, &data));
            data.count = n - 1; data.points = pts; data.types = 0; status("data less notypes", GdipGetPathData(p, &data));
            data.types = types;
            data.count = n; data.points = 0; status("data nopoints", GdipGetPathData(p, &data));
            status("data null", GdipGetPathData(p, 0));
        }
        for (i = 0; i < 800; i++) q[i] = -999;
        status("pointsi", GdipGetPathPointsI(p, q, n));
        for (i = 0; i < 2 * n && i < 40; i++) { say_dec((DWORD)q[i]); say(" "); }
        end_line();
        status("pointsi more", GdipGetPathPointsI(p, q, n + 1));
        status("pointsi less", GdipGetPathPointsI(p, q, n - 1));
        status("pointsi zero", GdipGetPathPointsI(p, q, 0));
        status("transform", GdipTransformPath(p, m));
        dump(p);
        status("transform null", GdipTransformPath(p, 0));
        status("flatten", GdipFlattenPath(p, 0, bits(0.25f)));
        dump(p);
        p = shape(k);
        status("flatten m", GdipFlattenPath(p, m, bits(0.25f)));
        dump(p);
        if (k < 2 || k == 4) {
            p = shape(k);
            status("flatten 1", GdipFlattenPath(p, 0, bits(1.0f)));
            n = 0; GdipGetPointCount(p, &n); ints("flat count", 0, &n, 1);
            p = shape(k);
            status("flatten 0", GdipFlattenPath(p, 0, bits(0.0f)));
            n = 0; GdipGetPointCount(p, &n); ints("flat count", 0, &n, 1);
        }
    }
    status("null path", GdipTransformPath(0, m));
    status("null path", GdipFlattenPath(0, 0, bits(0.25f)));
    GdipCreateFromHDC(surface(), &g);
    for (k = 0; k < 8; k++) {
        static const float t[8][4] = {{0.25f, 0.5f, 1, 1}, {-0.5f, -1.5f, 1, 1}, {0.75f, 0.25f, 1, 1}, {0, 0, 3, 3}, {0.5f, 0.5f, 0.7f, 1.3f}, {0, 0, 1, 1}, {-2.5f, 100.25f, 1, 1}, {0, 0, 0.1f, 0.3f}};
        GPOBJ c = 0;
        int r[4];
        DWORD s;
        GdipCreateFromHDC(surface(), &c);
        GdipSetClipRect(c, bits(1.5f), bits(2.25f), bits(10.5f), bits(7.75f), 0);
        GdipTranslateWorldTransform(c, bits(t[k][0]), bits(t[k][1]), 0);
        GdipScaleWorldTransform(c, bits(t[k][2]), bits(t[k][3]), 0);
        { DWORD f[4]; s = GdipGetClipBounds(c, f); hexes("clip", s, f); s = GdipGetVisibleClipBounds(c, f); hexes("visible", s, f); }
        s = GdipGetClipBoundsI(c, r); ints("clipi", s, r, 4);
        s = GdipGetVisibleClipBoundsI(c, r); ints("visiblei", s, r, 4);
    }
    {
        int r[4];
        DWORD s = GdipGetClipBoundsI(g, r); ints("clipi open", s, r, 4);
        status("clipi null", GdipGetClipBoundsI(g, 0));
        status("visiblei null", GdipGetVisibleClipBoundsI(0, r));
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
