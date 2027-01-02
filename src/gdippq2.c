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
static void go(GPOBJ p) { status("flatten", GdipFlattenPath(p, 0, bits(0.25f))); dump(p); }
void entry(void) {
    DWORD token = gp_start();
    GPOBJ p;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreatePath(0, &p);
    GdipAddPathLine(p, bits(0.1f), bits(0.33f), bits(7.77f), bits(1.03f));
    GdipAddPathBezier(p, bits(7.77f), bits(1.03f), bits(10.1f), bits(9.01f), bits(20.9f), bits(-3.33f), bits(25.03f), bits(7.07f));
    GdipAddPathLine(p, bits(30.01f), bits(2.02f), bits(31.31f), bits(3.03f));
    go(p);
    GdipCreatePath(0, &p);
    GdipAddPathBezier(p, bits(0.1f), bits(0.2f), bits(0.1f), bits(0.2f), bits(0.1f), bits(0.2f), bits(0.1f), bits(0.2f));
    go(p);
    GdipCreatePath(0, &p);
    GdipAddPathBezier(p, bits(1.03f), bits(2.03f), bits(1.5f), bits(2.5f), bits(2.0f), bits(2.0f), bits(1.03f), bits(2.03f));
    GdipClosePathFigure(p);
    go(p);
    GdipCreatePath(0, &p);
    GdipAddPathBezier(p, bits(-1000000.3f), bits(5), bits(0), bits(9000000.0f), bits(3), bits(4), bits(5), bits(6));
    go(p);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
