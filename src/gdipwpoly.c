/* 太いペン (1.5 画素より太い) の多角形と折れ線の枠線の画素を書く。x64 は REAL の引数を浮動小数点の型で渡す。 */
#include "gdiplus.h"
#ifdef _WIN64
typedef float FLOATARG;
#define F(x) (x)
#else
typedef DWORD FLOATARG;
#define F(x) bits(x)
#endif
static DWORD bits(float f);
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, FLOATARG width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, FLOATARG x, FLOATARG y, int order);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, FLOATARG x, FLOATARG y, int order);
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
    GdipCreatePen1(color, F(width), unit, &pen);
}
static void shut(void) { GdipDeletePen(pen); GdipDeleteGraphics(g); GdipDisposeImage(image); }
IMPORT DWORD WINAPI GdipDrawPolygon(GPOBJ g, GPOBJ pen, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipDrawPolygonI(GPOBJ g, GPOBJ pen, const int *pts, int n);
IMPORT DWORD WINAPI GdipDrawLines(GPOBJ g, GPOBJ pen, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipDrawLinesI(GPOBJ g, GPOBJ pen, const int *pts, int n);
static const float SHAPES[12][14] = {{1, 3, 12, 8, 27, 4, 7, 20}, {1, 3, 6, 5, 28, 7, 14, 20}, {1, 5, 5, 5, 16, 5, 27, 5, 27, 19, 5, 19}, {1, 3, 4, 12, 28, 9, 28, 15}, {1, 4, 5, 5, 22, 5, 22, 5, 22, 18}, {1, 4, 5, 5, 25, 18, 25, 5, 5, 18}, {0, 3, 5, 5, 28, 7, 14, 20}, {0, 6, 5, 5, 16, 5, 16, 12, 26, 12, 26, 20, 5, 20}, {0, 3, 3, 10, 28, 12, 3, 14}, {0, 4, 5.5f, 4.25f, 26.75f, 8.5f, 9.25f, 19.75f, 22, 21}, {1, 4, 4.5f, 6.25f, 27.75f, 4.5f, 24, 19.5f, 8.25f, 21.5f}, {0, 3, 5, 5, 16, 5, 27, 5}};
static const float WIDTHS[5] = {2, 3, 4.5f, 6, 9};
static DWORD pts[16];
static int whole[16];
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int w, r, i, k = 0;
    DWORD s;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (w = 0; w < 5; w++) for (r = 0; r < 12; r++) {
        int closed = (int)SHAPES[r][0], n = (int)SHAPES[r][1];
        if ((w + r) % 2) continue;
        for (i = 0; i < 2 * n; i++) { pts[i] = bits(SHAPES[r][2 + i]); whole[i] = (int)SHAPES[r][2 + i]; }
        open(0xff000000u, WIDTHS[w], (r % 3 == 0) ? 0 : 2, r % 4 == 2 ? 4 : 0);
        if (r % 5 == 1) s = closed ? GdipDrawPolygonI(g, pen, whole, n) : GdipDrawLinesI(g, pen, whole, n);
        else s = closed ? GdipDrawPolygon(g, pen, pts, n) : GdipDrawLines(g, pen, pts, n);
        picture("shape", k++, s); shut();
    }
    for (r = 0; r < 12; r += 3) {
        int closed = (int)SHAPES[r][0], n = (int)SHAPES[r][1];
        for (i = 0; i < 2 * n; i++) pts[i] = bits(SHAPES[r][2 + i] * 0.5f);
        open(0x90008000u, 2.5f, 0, r % 2 ? 4 : 0);
        GdipScaleWorldTransform(g, F(1.75f), F(1.75f), 0);
        GdipTranslateWorldTransform(g, F(1.25f), F(0.75f), 0);
        s = closed ? GdipDrawPolygon(g, pen, pts, n) : GdipDrawLines(g, pen, pts, n);
        picture("scaled", r, s); shut();
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
