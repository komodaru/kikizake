#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageRectI(GPOBJ g, GPOBJ image, int x, int y, int width, int height);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);

static DWORD source[64], canvas[64 * 64];

// 幅 sw (高さ 1) か高さ sw (幅 1) の白黒の絵を dw へ伸ばし、行 (列) の値を出す。
static void one(int sw, int dw, int down, int at, int mode) {
    GPOBJ from = 0, image = 0, g = 0;
    int i;
    for (i = 0; i < 64; i++) source[i] = mode == 5 ? 0xff000000u | (DWORD)(i * 7 + 9) : (i & 1) ? 0xff000000u : 0xffffffffu;
    for (i = 0; i < 64 * 64; i++) canvas[i] = 0xff000000u;
    GdipCreateBitmapFromScan0(down ? 1 : sw, down ? sw : 1, 4, 0x26200a, (PIXEL_BYTE *)source, &from);
    GdipCreateBitmapFromScan0(64, 64, 256, 0x26200a, (PIXEL_BYTE *)canvas, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetInterpolationMode(g, mode);
    GdipDrawImageRectI(g, from, down ? 0 : at, down ? at : 0, down ? 1 : dw, down ? dw : 1);
    say_hex((DWORD)(mode << 24 | sw << 16 | dw << 8 | down)); say(" "); say_hex((DWORD)at);
    for (i = 0; i < dw; i++) { int p = at + i; if (p < 0 || p >= 64) continue; say(" "); say_hex(canvas[down ? p * 64 : p] & 255); }
    end_line();
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
    GdipDisposeImage(from);
}

void entry(void) {
    DWORD token; int dw, a, mode;
    static const int DW[12] = {10, 3, 12, 19, 5, 7, 11, 13, 14, 17, 23, 29};
    static const int AT[16] = {-9, -7, -5, -4, -3, -2, -1, 1, 3, 5, 7, 9, 13, 30, 41, 50};
    static const int M[7] = {5, 3, 0, 1, 2, 4, 9};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (mode = 0; mode < 3; mode++)
        for (a = 0; a < 16; a++)
            for (dw = 0; dw < 12; dw++) {
                one(7, DW[dw], 0, AT[a], M[mode]);
                if (dw < 4) one(4, DW[dw], 1, AT[a], M[mode]);
            }
    for (mode = 3; mode < 7; mode++)
        for (dw = 0; dw < 12; dw++) { one(7, DW[dw], 0, 0, M[mode]); one(7, DW[dw], 0, 5, M[mode]); }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
