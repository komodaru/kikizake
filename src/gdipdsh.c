/* 点線のペンの状態と描いた画素を測る。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, DWORD width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipDrawLine(GPOBJ g, GPOBJ p, DWORD a, DWORD b, DWORD c, DWORD d);
IMPORT DWORD WINAPI GdipSetPenDashStyle(GPOBJ pen, int style);
IMPORT DWORD WINAPI GdipGetPenDashStyle(GPOBJ pen, int *style);
IMPORT DWORD WINAPI GdipSetPenDashArray(GPOBJ pen, const DWORD *dash, int count);
IMPORT DWORD WINAPI GdipGetPenDashArray(GPOBJ pen, DWORD *dash, int count);
IMPORT DWORD WINAPI GdipGetPenDashCount(GPOBJ pen, int *count);
IMPORT DWORD WINAPI GdipSetPenDashOffset(GPOBJ pen, DWORD offset);
IMPORT DWORD WINAPI GdipGetPenDashOffset(GPOBJ pen, DWORD *offset);
static DWORD pixels[1024];
static GPOBJ image, g;

static void state(GPOBJ pen) {
    int style = 99, count = 99, i;
    DWORD values[8], offset = 0x12345678;
    for (i = 0; i < 8; i++) values[i] = 0xcccccccc;
    say(" s"); say_status(GdipGetPenDashStyle(pen, &style)); say(" "); say_dec((DWORD)style);
    say(" n"); say_status(GdipGetPenDashCount(pen, &count)); say(" "); say_dec((DWORD)count);
    say(" a"); say_status(GdipGetPenDashArray(pen, values, count > 0 && count <= 8 ? count : 8));
    say_words(values, 8);
    say(" o"); say_status(GdipGetPenDashOffset(pen, &offset)); say(" "); say_hex(offset);
    end_line();
}

static void shot(const char *name, GPOBJ pen, DWORD x0, DWORD y0, DWORD x1, DWORD y1) {
    int x, y;
    say(name); say_status(GdipDrawLine(g, pen, x0, y0, x1, y1));
    end_line();
    for (y = 0; y < 32; y++) {
        DWORD bits = 0;
        for (x = 0; x < 32; x++) if (pixels[y * 32 + x] >> 24) bits |= 1u << x;
        if (bits) { say_dec(y); say(":"); say_hex(bits); say(" "); }
    }
    for (x = 0; x < 1024; x++) pixels[x] = 0;
    end_line();
}

void entry(void) {
    DWORD token = gp_start();
    static const DWORD W[3] = {0x3f800000, 0x40400000, 0x40a00000};
    static const DWORD custom[5] = {0x40000000, 0x3f800000, 0x3f000000, 0x40400000, 0x3fc00000};
    static const DWORD bad[3] = {0x40000000, 0, 0xbf800000};
    GPOBJ pen = 0;
    int style, w, offset;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, ARGB, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetSmoothingMode(g, 3);
    GdipCreatePen1(0xffffffff, 0x40000000, 2, &pen);
    say("new"); state(pen);
    for (style = -1; style < 7; style++) {
        say("style "); say_dec((DWORD)style); say(" "); SetLastError(MARK); say_status(GdipSetPenDashStyle(pen, style)); state(pen);
    }
    say("arr4 "); say_status(GdipSetPenDashArray(pen, custom, 4)); state(pen);
    say("arr1 "); say_status(GdipSetPenDashArray(pen, custom, 1)); state(pen);
    say("arr5 "); say_status(GdipSetPenDashArray(pen, custom, 5)); state(pen);
    say("arr0 "); say_status(GdipSetPenDashArray(pen, custom, 0)); state(pen);
    say("arrbad "); say_status(GdipSetPenDashArray(pen, bad, 2)); state(pen);
    say("arrneg "); say_status(GdipSetPenDashArray(pen, bad, 3)); state(pen);
    say("solid "); say_status(GdipSetPenDashStyle(pen, 0)); state(pen);
    say("dot "); say_status(GdipSetPenDashStyle(pen, 2)); state(pen);
    say("custom "); say_status(GdipSetPenDashStyle(pen, 5)); state(pen);
    say("off "); say_status(GdipSetPenDashOffset(pen, 0xc0200000)); state(pen);
    GdipDeletePen(pen);
    for (w = 0; w < 3; w++) for (style = 1; style < 5; style++) {
        GdipCreatePen1(0xffffffff, W[w], 2, &pen);
        GdipSetPenDashStyle(pen, style);
        say("w"); say_dec(w); say(" st"); say_dec(style);
        shot(" h", pen, 0x40000000, 0x41200000, 0x41f00000, 0x41200000);
        shot(" v", pen, 0x41200000, 0x40000000, 0x41200000, 0x41f00000);
        shot(" d", pen, 0x40000000, 0x40000000, 0x41f00000, 0x41a00000);
        shot(" r", pen, 0x41f00000, 0x41200000, 0x40000000, 0x41200000);
        GdipDeletePen(pen);
    }
    for (offset = 0; offset < 4; offset++) {
        static const DWORD O[4] = {0x3f000000, 0x3f800000, 0x40200000, 0xbf800000};
        GdipCreatePen1(0xffffffff, W[1], 2, &pen);
        GdipSetPenDashStyle(pen, 1);
        GdipSetPenDashOffset(pen, O[offset]);
        say("off"); say_dec(offset);
        shot(" h", pen, 0x40000000, 0x41200000, 0x41f00000, 0x41200000);
        GdipDeletePen(pen);
    }
    GdipCreatePen1(0xffffffff, W[0], 2, &pen);
    GdipSetPenDashArray(pen, custom, 4);
    shot("custom1", pen, 0x40000000, 0x41200000, 0x41f00000, 0x41200000);
    shot("customshort", pen, 0x40000000, 0x41200000, 0x40400000, 0x41200000);
    GdipDeletePen(pen);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
