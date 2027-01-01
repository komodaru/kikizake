/* 太いペンの点線の画素: 太さ・形・長さの並び・始めの位置と線の向きごとの画素の数と要約。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, DWORD width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipDrawLine(GPOBJ g, GPOBJ p, DWORD a, DWORD b, DWORD c, DWORD d);
IMPORT DWORD WINAPI GdipSetPenDashStyle(GPOBJ pen, int style);
IMPORT DWORD WINAPI GdipSetPenDashArray(GPOBJ pen, const float *dash, int count);
IMPORT DWORD WINAPI GdipSetPenDashOffset(GPOBJ pen, DWORD offset);
static DWORD pixels[4096];
static GPOBJ image, g;

/* 引いた状態と、塗った画素の数と FNV の要約を書いて、絵を消す。 */
static void measured(GPOBJ pen, const DWORD *l) {
    DWORD sum = 2166136261u, count = 0;
    int x;
    say_status(GdipDrawLine(g, pen, l[0], l[1], l[2], l[3]));
    for (x = 0; x < 4096; x++) {
        count += pixels[x] >> 24 != 0;
        sum = (sum ^ pixels[x]) * 16777619u;
        pixels[x] = 0;
    }
    say(" "); say_dec(count); say(" "); say_hex(sum); end_line();
}

void entry(void) {
    DWORD token = gp_start();
    /* 1, 2, 4, 6 と 12 */
    static const DWORD X[5] = {0x40400000, 0x40800000, 0x40c00000, 0x41000000, 0x41600000};
    /* -1、3.25、-0.75、-0.9 */
    static const DWORD O[4] = {0xbf800000, 0x40500000, 0xbf400000, 0xbf666666};
    int o, k;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(64, 64, 256, ARGB, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetSmoothingMode(g, 3);
    for (o = 0; o < 4; o++) for (k = 0; k < 5; k++) {
        GPOBJ pen = 0;
        DWORD l[4] = {0x40000000, 0x41200000, 0, 0x41200000};
        l[2] = X[k];
        GdipCreatePen1(0xffffffff, 0x40400000, 2, &pen);
        GdipSetPenDashStyle(pen, 1);
        GdipSetPenDashOffset(pen, O[o]);
        say("o"); say_dec(o); say(" k"); say_dec(k); say(" ");
        measured(pen, l);
        GdipDeletePen(pen);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
