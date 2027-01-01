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
    end_line(); gp_flush();
}

static void shot(const char *name, GPOBJ pen, DWORD x0, DWORD y0, DWORD x1, DWORD y1) {
    int x, y;
    say(name); say_status(GdipDrawLine(g, pen, x0, y0, x1, y1));
    end_line(); gp_flush();
    for (y = 0; y < 32; y++) {
        DWORD bits = 0;
        for (x = 0; x < 32; x++) if (pixels[y * 32 + x] >> 24) bits |= 1u << x;
        if (bits) { say_dec(y); say(":"); say_hex(bits); say(" "); }
    }
    for (x = 0; x < 1024; x++) pixels[x] = 0;
    end_line(); gp_flush();
}

IMPORT DWORD WINAPI GdipClonePen(GPOBJ pen, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawLines(GPOBJ g, GPOBJ pen, const DWORD *points, int count);
IMPORT DWORD WINAPI GdipDrawRectangle(GPOBJ g, GPOBJ pen, DWORD x, DWORD y, DWORD w, DWORD h);
IMPORT DWORD WINAPI GdipSetPenDashCap197819(GPOBJ pen, int cap);

static void poly(const char *name, GPOBJ pen) {
    static const DWORD P[6] = {0x40000000, 0x40800000, 0x41880000, 0x40800000, 0x41880000, 0x41d80000};
    int x, y;
    say(name); say_status(GdipDrawLines(g, pen, P, 3)); end_line(); gp_flush();
    for (y = 0; y < 32; y++) {
        DWORD bits = 0;
        for (x = 0; x < 32; x++) if (pixels[y * 32 + x] >> 24) bits |= 1u << x;
        if (bits) { say_dec(y); say(":"); say_hex(bits); say(" "); }
    }
    for (x = 0; x < 1024; x++) pixels[x] = 0;
    end_line(); gp_flush();
}

void entry(void) {
    DWORD token = gp_start();
    static const DWORD three[3] = {0x40000000, 0x3f800000, 0x40400000};
    static const DWORD huge[2] = {0x7f7fffff, 0x3f800000};
    static const DWORD tiny[2] = {0x3dcccccd, 0x3dcccccd};
    static const DWORD nan[2] = {0x7fc00000, 0x3f800000};
    static const DWORD inf[2] = {0x7f800000, 0x3f800000};
    GPOBJ pen = 0, copy = 0;
    DWORD values[8], offset;
    int count, i, cap;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, ARGB, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetSmoothingMode(g, 3);
    GdipCreatePen1(0xffffffff, 0x3f800000, 2, &pen);
    say("custom_from_solid "); say_status(GdipSetPenDashStyle(pen, 5)); state(pen);
    say("set3 "); say_status(GdipSetPenDashArray(pen, three, 3)); state(pen);
    for (i = -1; i < 6; i += 2) {
        say("get "); say_dec((DWORD)i); say_status(GdipGetPenDashArray(pen, values, i)); end_line(); gp_flush();
    }
    say("getnull "); say_status(GdipGetPenDashArray(pen, NULL, 3)); say_status(GdipGetPenDashStyle(pen, NULL)); say_status(GdipGetPenDashCount(pen, NULL)); say_status(GdipGetPenDashOffset(pen, NULL)); end_line(); gp_flush();
    say("nullpen "); say_status(GdipGetPenDashStyle(NULL, &count)); say_status(GdipSetPenDashStyle(NULL, 1)); say_status(GdipSetPenDashArray(NULL, three, 3)); say_status(GdipSetPenDashArray(pen, NULL, 3)); say_status(GdipSetPenDashOffset(NULL, 0)); end_line(); gp_flush();
    say("neg "); say_status(GdipSetPenDashArray(pen, three, -1)); state(pen);
    say("huge "); say_status(GdipSetPenDashArray(pen, huge, 2)); state(pen);
    say("tiny "); say_status(GdipSetPenDashArray(pen, tiny, 2)); state(pen);
    say("nan "); say_status(GdipSetPenDashArray(pen, nan, 2)); state(pen);
    say("inf "); say_status(GdipSetPenDashArray(pen, inf, 2)); state(pen);
    say("offnan "); say_status(GdipSetPenDashOffset(pen, 0x7fc00000)); state(pen);
    GdipSetPenDashStyle(pen, 3);
    GdipSetPenDashOffset(pen, 0x3fc00000);
    say("clone "); say_status(GdipClonePen(pen, &copy)); state(copy);
    say("solid_then_custom "); GdipSetPenDashStyle(copy, 0); say_status(GdipSetPenDashStyle(copy, 5)); state(copy);
    GdipDeletePen(copy);
    GdipDeletePen(pen);
    GdipCreatePen1(0xffffffff, 0x3f800000, 2, &pen);
    GdipSetPenDashArray(pen, three, 3);
    shot("odd1", pen, 0x40000000, 0x41200000, 0x41f00000, 0x41200000);
    GdipSetPenDashStyle(pen, 1);
    poly("poly1", pen);
    say("rect"); say_status(GdipDrawRectangle(g, pen, 0x40800000, 0x40800000, 0x41a00000, 0x41a00000)); end_line(); gp_flush();
    for (i = 0; i < 1024; i++) pixels[i] = 0;
    GdipSetPenDashOffset(pen, 0x42c80000);
    shot("off100", pen, 0x40000000, 0x41200000, 0x41f00000, 0x41200000);
    GdipDeletePen(pen);
    for (cap = 0; cap < 4; cap++) {
        static const int CAPS[4] = {0, 2, 3, 1};
        GdipCreatePen1(0xffffffff, 0x40a00000, 2, &pen);
        GdipSetPenDashStyle(pen, 2);
        say("cap"); say_dec(CAPS[cap]); say(" "); say_status(GdipSetPenDashCap197819(pen, CAPS[cap]));
        shot(" h", pen, 0x40800000, 0x41200000, 0x41e00000, 0x41200000);
        GdipDeletePen(pen);
    }
    GdipCreatePen1(0xffffffff, 0x00000000, 2, &pen);
    GdipSetPenDashStyle(pen, 1);
    shot("zero", pen, 0x40000000, 0x41200000, 0x41f00000, 0x41200000);
    GdipDeletePen(pen);
    GdipCreatePen1(0xffffffff, 0x3f000000, 2, &pen);
    GdipSetPenDashStyle(pen, 1);
    shot("half", pen, 0x40000000, 0x41200000, 0x41f00000, 0x41200000);
    GdipDeletePen(pen);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
