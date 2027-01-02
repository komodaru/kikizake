/* 太いペン (1.5 画素より太い) の長方形の枠線の画素を書く。 */
#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawRectangle(GPOBJ g, GPOBJ pen, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipDrawRectangleI(GPOBJ g, GPOBJ pen, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipDrawRectangles(GPOBJ g, GPOBJ pen, const REAL *rects, int count);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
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
static const float RECTS[7][4] = {{5, 5, 20, 12}, {4.5f, 6.25f, 18.75f, 11.5f}, {3, 3, 2, 10}, {10, 8, 16, 1}, {2.3f, 2.7f, 9.1f, 9.9f}, {6, 6, 8, 8}, {12.5f, 12.5f, 5, 5}};
static const float WIDTHS[6] = {1.75f, 2, 2.5f, 3, 5, 10};
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int w, r, k = 0;
    DWORD s;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (w = 0; w < 6; w++) for (r = 0; r < 7; r++) {
        const float *p = RECTS[r];
        open(0xff000000u, WIDTHS[w], (r & 1) * 2, (w + r) % 3 == 0 ? 4 : 0);
        s = GdipDrawRectangle(g, pen, bits(p[0]), bits(p[1]), bits(p[2]), bits(p[3]));
        picture("rect", k++, s); shut();
    }
    open(0xff000000u, 3, 2, 0);
    s = GdipDrawRectangleI(g, pen, 4, 4, 20, 14);
    picture("whole", 0, s); shut();
    open(0x80ff0000u, 4, 0, 0);
    {
        static DWORD many[12];
        const float from[12] = {3, 3, 14, 10, 8, 8, 16, 12, 20, 2, 0, 9};
        int i;
        for (i = 0; i < 12; i++) many[i] = bits(from[i]);
        s = GdipDrawRectangles(g, pen, many, 3);
    }
    picture("many", 0, s); shut();
    open(0xff000000u, 4, 2, 0);
    s = GdipDrawRectangle(g, pen, bits(8), bits(8), bits(-5), bits(6));
    picture("negative", 0, s); shut();
    open(0xff000000u, 3, 0, 0);
    GdipScaleWorldTransform(g, bits(2), bits(2), 0);
    s = GdipDrawRectangle(g, pen, bits(2), bits(2), bits(9), bits(6));
    picture("scaled", 0, s); shut();
    open(0xff000000u, 2, 0, 4);
    GdipScaleWorldTransform(g, bits(1.5f), bits(1.5f), 0);
    GdipTranslateWorldTransform(g, bits(1.25f), bits(0.5f), 0);
    s = GdipDrawRectangle(g, pen, bits(3), bits(3), bits(12), bits(9));
    picture("smooth", 0, s); shut();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
