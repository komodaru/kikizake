#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageRectI(GPOBJ g, GPOBJ image, int x, int y, int width, int height);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, DWORD x, DWORD y, int order);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, DWORD x, DWORD y, int order);

static DWORD source[64], canvas[64 * 2];

// 7 画素の白黒の絵を、移動と拡大の変換をかけて描く。
static void one(int mode, int tx, int ty, DWORD scale, int x, int w, int down) {
    GPOBJ from = 0, image = 0, g = 0;
    int i; DWORD status;
    for (i = 0; i < 7; i++) source[i] = mode == 5 ? 0xff000000u | (DWORD)(i * 31 + 10) : (i & 1) ? 0xff000000u : 0xffffffffu;
    for (i = 0; i < 128; i++) canvas[i] = 0xff000000u;
    GdipCreateBitmapFromScan0(down ? 1 : 7, down ? 7 : 1, down ? 4 : 28, 0x26200a, (PIXEL_BYTE *)source, &from);
    GdipCreateBitmapFromScan0(down ? 2 : 64, down ? 64 : 2, down ? 8 : 256, 0x26200a, (PIXEL_BYTE *)canvas, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetInterpolationMode(g, mode);
    GdipTranslateWorldTransform(g, down ? 0 : (DWORD)tx, down ? (DWORD)tx : 0, 0);
    GdipScaleWorldTransform(g, down ? 0x3f800000 : scale, down ? scale : 0x3f800000, 0);
    status = down ? GdipDrawImageRectI(g, from, 0, x, 1, w) : GdipDrawImageRectI(g, from, x, 0, w, 1);
    say_hex((DWORD)(mode << 4 | down)); say(" "); say_hex((DWORD)tx); say(" "); say_hex(scale); say(" "); say_hex((DWORD)x); say(" "); say_hex((DWORD)w); say(" "); say_status(status);
    for (i = 0; i < 48; i++) { say(" "); say_hex(canvas[down ? i * 2 : i] & 255); }
    end_line();
    (void)ty;
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
    GdipDisposeImage(from);
}

void entry(void) {
    DWORD token; int m, t, s, x, w, d;
    // 移動: 整数と小数。拡大: 整数、半分、小数
    static const DWORD T[9] = {0, 0x3f800000, 0x40400000, 0x3f000000, 0x3e800000, 0x3f400000, 0x3fc00000, 0x40200000, 0xc0400000};
    static const DWORD S[8] = {0x3f800000, 0x40000000, 0x40400000, 0x3f000000, 0x3fc00000, 0x3fa00000, 0x40200000, 0x3eaaaaab};
    static const int X[3] = {0, 2, 5};
    static const int W[5] = {3, 7, 10, 12, 19};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (m = 3; m <= 5; m += 2)
        for (t = 0; t < 9; t++) for (s = 0; s < 8; s++) for (x = 0; x < 3; x++) for (w = 0; w < 5; w += 2) {
            one(m, (int)T[t], 0, S[s], X[x], W[w], 0);
        }
    for (m = 3; m <= 5; m += 2)
        for (t = 0; t < 9; t += 2) for (s = 0; s < 8; s += 2) for (x = 0; x < 3; x += 2) {
            one(m, (int)T[t], 0, S[s], X[x], 10, 1);
        }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
