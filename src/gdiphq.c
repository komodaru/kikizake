#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
// 双三次の補間で伸び縮みする GdipDrawImage の系統。大きさ、位置、合成の仕方、半透明の元、切り抜きを変えて描き、
// 絵の全画素のハッシュと、一行と一列を出す。
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageRectI(GPOBJ g, GPOBJ image, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetCompositingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int combine);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, DWORD dx, DWORD dy, int order);
IMPORT DWORD WINAPI GdipRotateWorldTransform(GPOBJ g, DWORD angle, int order);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, DWORD sx, DWORD sy, int order);
IMPORT DWORD WINAPI GdipCreateMatrix2(DWORD a, DWORD b, DWORD c, DWORD d, DWORD x, DWORD y, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);
IMPORT DWORD WINAPI GdipMultiplyWorldTransform(GPOBJ g, GPOBJ m, int order);

static DWORD source[64 * 64], canvas[96 * 8];
static const DWORD CASES[][4] = {
    {6, 9, 9, 0},
    {6, 9, 18, 0},
    {6, 9, 27, 0},
    {6, 9, 36, 0},
    {6, 9, 13, 0},
    {6, 18, 9, 0},
    {6, 27, 9, 0},
    {6, 36, 9, 0},
    {6, 13, 9, 0},
    {6, 64, 16, 0},
    {6, 9, 9, 1},
    {6, 9, 36, 1},
    {6, 36, 9, 1},
    {7, 9, 9, 0},
    {7, 9, 18, 0},
    {7, 9, 27, 0},
    {7, 9, 36, 0},
    {7, 9, 13, 0},
    {7, 18, 9, 0},
    {7, 27, 9, 0},
    {7, 36, 9, 0},
    {7, 13, 9, 0},
    {7, 64, 16, 0},
    {7, 9, 9, 1},
    {7, 9, 36, 1},
    {7, 36, 9, 1},
};

void entry(void) {
    DWORD token; int c, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (c = 0; c < 26; c++) {
        const DWORD *k = CASES[c];
        GPOBJ from = 0, image = 0, g = 0; DWORD status;
        int sw = (int)k[1], dw = (int)k[2], sh = 9, middle = sw / 2;
        for (i = 0; i < sw * sh; i++) source[i] = (i % sw) == middle ? 0xffffffffu : (k[3] ? 0x00000000u : 0xff000000u);
        for (i = 0; i < 96 * 8; i++) canvas[i] = 0xff336699u;
        GdipCreateBitmapFromScan0(sw, sh, sw * 4, 0x26200a, (PIXEL_BYTE *)source, &from);
        GdipCreateBitmapFromScan0(96, 8, 384, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetInterpolationMode(g, (int)k[0]);
        GdipSetCompositingMode(g, 1);
        status = GdipDrawImageRectI(g, from, 2, 0, dw, 8);
        say_hex((DWORD)c); say(" "); say_status(status);
        say(" |"); for (i = 0; i < dw + 4; i++) { say(" "); say_hex(canvas[4 * 96 + i]); }
        say(" |"); for (i = 0; i < 8; i++) { say(" "); say_hex(canvas[i * 96 + 2 + dw / 2]); }
        end_line();
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        GdipDisposeImage(from);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
