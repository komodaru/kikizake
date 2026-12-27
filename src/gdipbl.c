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
static void one(int sw, int dw, int down, int at) {
    GPOBJ from = 0, image = 0, g = 0;
    int i;
    for (i = 0; i < 64; i++) source[i] = (i & 1) ? 0xffffffffu : 0xff000000u;
    for (i = 0; i < 64 * 64; i++) canvas[i] = 0xff000000u;
    GdipCreateBitmapFromScan0(down ? 1 : sw, down ? sw : 1, 4, 0x26200a, (PIXEL_BYTE *)source, &from);
    GdipCreateBitmapFromScan0(64, 64, 256, 0x26200a, (PIXEL_BYTE *)canvas, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetInterpolationMode(g, 3);
    GdipDrawImageRectI(g, from, down ? 0 : at, down ? at : 0, down ? 1 : dw, down ? dw : 1);
    say_hex((DWORD)(sw << 16 | dw << 8 | down << 7 | at));
    for (i = 0; i < dw; i++) { say(" "); say_hex(canvas[down ? (at + i) * 64 : at + i] & 255); }
    end_line();
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
    GdipDisposeImage(from);
}

void entry(void) {
    DWORD token; int sw, dw, a;
    static const int SW[5] = {2, 3, 4, 5, 7};
    static const int AT[4] = {0, 1, 3, 17};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (sw = 0; sw < 5; sw++)
        for (dw = 1; dw <= 40; dw++) one(SW[sw], dw, 0, 0);
    for (a = 0; a < 4; a++) { one(4, 12, 0, AT[a]); one(4, 12, 1, AT[a]); one(3, 7, 0, AT[a]); }
    for (dw = 1; dw <= 40; dw++) one(4, dw, 1, 0);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
