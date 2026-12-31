#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int x0, int y0, int x1, int y1);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int unit);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ g, DWORD scale);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
static DWORD pixels[1024];
static GPOBJ g, image;
IMPORT DWORD WINAPI GdipCreateMatrix2(DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD c, GPOBJ *b);
IMPORT DWORD WINAPI GdipFillPolygon(GPOBJ g, GPOBJ b, const void *p, int n, int mode);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ b);
IMPORT DWORD WINAPI GdipFillPolygonI(GPOBJ g, GPOBJ b, const void *p, int n, int mode);
IMPORT DWORD WINAPI GdipFillPolygon2(GPOBJ g, GPOBJ b, const void *p, int n);
IMPORT DWORD WINAPI GdipFillPolygon2I(GPOBJ g, GPOBJ b, const void *p, int n);
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipCreateMatrix2(DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f, GPOBJ *made);
static void tell(const char *name, DWORD st) {
    DWORD sum = 2166136261u;
    int i;
    for (i = 0; i < 1024; i++) sum = (sum ^ pixels[i]) * 16777619u;
    say(name); say(" "); say_hex(st); say(" "); say_hex(sum); end_line(); gp_flush();
    for (i = 0; i < 1024; i++) pixels[i] = 0;
}
IMPORT DWORD WINAPI GdipCreateHatchBrush(int style, DWORD fore, DWORD back, GPOBJ *b);
IMPORT DWORD WINAPI GdipCreateLineBrushI(const int *a, const int *b, DWORD c1, DWORD c2, int wrap, GPOBJ *made);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ b, int x, int y, int w, int h);
static void rows(const char *name, DWORD st) {
    int i, y;
    say(name); say(" "); say_hex(st); end_line();
    for (y = 4; y < 14; y++) { say("row"); for (i = 0; i < 20; i++) { say(" "); say_hex(pixels[y * 32 + i]); } end_line(); }
    for (i = 0; i < 1024; i++) pixels[i] = 0;
    gp_flush();
}
void entry(void) {
    DWORD token = gp_start();
    static const int P[14] = {2, 3, 25, 6, 14, 28, 4, 20, 20, 2, 27, 27, 1, 1};
    GPOBJ hatch = 0;
    int m;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreateHatchBrush(5, 0xff000000, 0x80ffffff, &hatch);
    for (m = 3; m < 5; m++) {
        GdipSetSmoothingMode(g, m);
        rows("poly", GdipFillPolygonI(g, hatch, P, 6, 0));
        rows("rect", GdipFillRectangleI(g, hatch, 0, 0, 30, 30));
    }
    GdiplusShutdown(token);
    ExitProcess(42);
}
