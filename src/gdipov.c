#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int x0, int y0, int x1, int y1);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int unit);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ g, REAL scale);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
static DWORD pixels[1024];
static GPOBJ g, image;
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD c, GPOBJ *b);
IMPORT DWORD WINAPI GdipFillPolygon(GPOBJ g, GPOBJ b, const void *p, int n, int mode);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ b);
IMPORT DWORD WINAPI GdipDrawPolygon(GPOBJ g, GPOBJ p, const void *pts, int n);
IMPORT DWORD WINAPI GdipDrawLines(GPOBJ g, GPOBJ p, const void *pts, int n);
IMPORT DWORD WINAPI GdipDrawRectangle(GPOBJ g, GPOBJ p, DWORD x, DWORD y, DWORD w, DWORD h);
IMPORT DWORD WINAPI GdipDrawRectangles(GPOBJ g, GPOBJ p, const void *r, int n);
IMPORT DWORD WINAPI GdipDrawLine(GPOBJ g, GPOBJ p, DWORD a, DWORD b, DWORD c, DWORD d);
IMPORT DWORD WINAPI GdipDrawPolygonI(GPOBJ g, GPOBJ p, const int *pts, int n);
IMPORT DWORD WINAPI GdipDrawLinesI(GPOBJ g, GPOBJ p, const int *pts, int n);
IMPORT DWORD WINAPI GdipDrawRectangleI(GPOBJ g, GPOBJ p, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ p, int a, int b, int c, int d);
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipCreateMatrix2(DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f, GPOBJ *m);
void entry(void) {
    DWORD token = gp_start();
    DWORD k, m, kind;
    GPOBJ pen = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    {
        static const DWORD R[8] = {0x40b80000, 0x41860000, 0x41960000, 0x41900000, 0x418c0000, 0x41800000, 0x41000000, 0x41b20000};
        static const DWORD M[6] = {0x3f5db3d7, 0x3f000000, 0xbf000000, 0x3f5db3d7, 0x41400000, 0x3f800000};
        GPOBJ matrix = 0;
        GdipCreateMatrix2(M[0], M[1], M[2], M[3], M[4], M[5], &matrix);
        GdipSetWorldTransform(g, matrix);
        for (k = 0; k < 2; k++) for (kind = 0; kind < 3; kind++) {
            int x, y;
            GdipCreatePen1(0xffffffff, k ? 0x3fc00000 : 0x3f800000, 0, &pen);
            GdipSetSmoothingMode(g, 4);
            if (kind == 2) GdipDrawRectangles(g, pen, R, 2);
            else GdipDrawRectangles(g, pen, R + 4 * kind, 1);
            say("c "); say_hex(k << 8 | kind); end_line();
            for (y = 0; y < 32; y++) { say("row"); for (x = 0; x < 32; x++) { say(" "); say_hex(pixels[y * 32 + x] >> 24); } end_line(); }
            for (x = 0; x < 1024; x++) pixels[x] = 0;
            gp_flush();
            GdipDeletePen(pen);
        }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
