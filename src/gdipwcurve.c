/* 太いペン (1.5 画素より太い) の曲線と道の枠線の画素を書く。 */
#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
int _fltused = 1;
static DWORD px[32 * 24];
static DWORD bits(float f) { union { float f; DWORD d; } u; u.f = f; return u.d; }
static void picture(const char *name, int k, DWORD s) {
    int x, y;
    say(name); say(" "); say_dec((DWORD)k); say(" "); say_dec(s); end_line();
    for (y = 0; y < 24; y++) {
        static const char digits[] = "0123456789abcdef";
        char row[33];
        for (x = 0; x < 32; x++) row[x] = digits[px[y * 32 + x] >> 28];
        row[32] = 0; say(row); end_line();
    }
}
static GPOBJ image, g, pen;
static void open(DWORD color, float width, int unit, int smooth) {
    int i;
    for (i = 0; i < 32 * 24; i++) px[i] = 0;
    GdipCreateBitmapFromScan0(32, 24, 128, 0x26200a, px, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetSmoothingMode(g, smooth);
    GdipCreatePen1(color, bits(width), unit, &pen);
}
static void shut(void) { GdipDeletePen(pen); GdipDeleteGraphics(g); GdipDisposeImage(image); }
IMPORT DWORD WINAPI GdipDrawEllipse(GPOBJ g, GPOBJ pen, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipDrawEllipseI(GPOBJ g, GPOBJ pen, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipDrawBezier(GPOBJ g, GPOBJ pen, REAL a, REAL b, REAL c, REAL d, REAL e, REAL f, REAL h, REAL i);
IMPORT DWORD WINAPI GdipDrawBeziers(GPOBJ g, GPOBJ pen, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipDrawArc(GPOBJ g, GPOBJ pen, REAL x, REAL y, REAL w, REAL h, REAL start, REAL sweep);
IMPORT DWORD WINAPI GdipDrawPie(GPOBJ g, GPOBJ pen, REAL x, REAL y, REAL w, REAL h, REAL start, REAL sweep);
IMPORT DWORD WINAPI GdipDrawPath(GPOBJ g, GPOBJ pen, GPOBJ path);
IMPORT DWORD WINAPI GdipCreatePath(int mode, GPOBJ *path);
IMPORT DWORD WINAPI GdipDeletePath(GPOBJ path);
IMPORT DWORD WINAPI GdipStartPathFigure(GPOBJ path);
IMPORT DWORD WINAPI GdipAddPathEllipse(GPOBJ path, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipAddPathLine(GPOBJ path, REAL x1, REAL y1, REAL x2, REAL y2);
static const float WIDTHS[4] = {2, 3, 4.5f, 7};
static DWORD curve_points[8];
static void path_of(GPOBJ path, int which) {
    if (which == 0) {
        GdipAddPathEllipse(path, bits(3), bits(3), bits(14), bits(12));
        GdipAddPathEllipse(path, bits(11), bits(8), bits(16), bits(13));
    } else {
        GdipAddPathLine(path, bits(3), bits(4), bits(27), bits(7));
        GdipStartPathFigure(path);
        GdipAddPathLine(path, bits(5), bits(19), bits(24), bits(13));
    }
}
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int w, r, i, k = 0;
    DWORD s = 0;
    static const float B[8] = {4, 20, 9, 1, 22, 24, 29, 5};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 8; i++) curve_points[i] = bits(B[i]);
    for (w = 0; w < 4; w++) for (r = 0; r < 9; r++) {
        if ((w + r) % 2 && r != 4) continue;
        open(0xff000000u, WIDTHS[w], r % 3 == 0 ? 0 : 2, r % 4 == 1 || w == 3 ? 4 : 0);
        if (r == 0) s = GdipDrawEllipse(g, pen, bits(5), bits(4), bits(21), bits(15));
        else if (r == 1) s = GdipDrawEllipseI(g, pen, 6, 5, 11, 11);
        else if (r == 2) s = GdipDrawBezier(g, pen, curve_points[0], curve_points[1], curve_points[2], curve_points[3], curve_points[4], curve_points[5], curve_points[6], curve_points[7]);
        else if (r == 3) s = GdipDrawBeziers(g, pen, curve_points, 4);
        else if (r == 4) s = GdipDrawArc(g, pen, bits(5), bits(4), bits(22), bits(16), bits(30), bits(210));
        else if (r == 5) s = GdipDrawPie(g, pen, bits(5), bits(4), bits(22), bits(16), bits(-40), bits(130));
        else if (r == 8) s = GdipDrawEllipse(g, pen, bits(8.5f), bits(6.25f), bits(6), bits(9));
        else {
            GPOBJ path = 0;
            GdipCreatePath(0, &path);
            path_of(path, r - 6);
            s = GdipDrawPath(g, pen, path);
            GdipDeletePath(path);
        }
        picture("curve", k++, s); shut();
    }
    open(0x70ff0000u, 5, 0, 4);
    s = GdipDrawEllipse(g, pen, bits(4), bits(4), bits(24), bits(16));
    picture("alpha", 0, s); shut();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
