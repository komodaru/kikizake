/* GdipSetPenCompoundArray の答えと描き方。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipGraphicsClear(GPOBJ g, DWORD color);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetPenCompoundArray(GPOBJ pen, const float *a, int count);
IMPORT DWORD WINAPI GdipGetPenCompoundCount(GPOBJ pen, int *count);
IMPORT DWORD WINAPI GdipGetPenCompoundArray(GPOBJ pen, float *a, int count);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int x1, int y1, int x2, int y2);
IMPORT DWORD WINAPI GdipClonePen(GPOBJ pen, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, float x, float y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
IMPORT DWORD WINAPI GdipSetPenDashStyle(GPOBJ pen, int style);
IMPORT DWORD WINAPI GdipSetPenWidth(GPOBJ pen, float width);
IMPORT DWORD WINAPI GdipDrawRectangleI(GPOBJ g, GPOBJ pen, int x, int y, int w, int h);
static void picture(const char *name, GPOBJ image) {
    DWORD c; int x, y;
    say(name); end_line();
    for (y = 0; y < 24; y++) {
        for (x = 0; x < 24; x++) { c = 0; GdipBitmapGetPixel(image, x, y, &c); say(c == 0xffff0000 ? "#" : c == 0xff000000 || c == 0 ? "." : "+"); }
        end_line();
    }
    gp_flush();
}
static void try_set(GPOBJ pen, const char *name, const float *a, int count) {
    int n = 77, i; float got[8];
    SetLastError(MARK);
    say(name); say(" "); say_status(GdipSetPenCompoundArray(pen, a, count));
    GdipGetPenCompoundCount(pen, &n); say(" "); say_dec(n);
    if (n > 0 && n <= 8) { say(" "); say_status(GdipGetPenCompoundArray(pen, got, n)); for (i = 0; i < n; i++) { say(" "); say_hex(*(DWORD *)&got[i]); } }
    end_line();
}
int _fltused = 1;
void entry(void) {
    static const float two[4] = {0.0f, 0.2f, 0.8f, 1.0f}, one[2] = {0.25f, 0.75f}, three[6] = {0, 0.1f, 0.4f, 0.6f, 0.9f, 1.0f};
    static const float back[4] = {0.0f, 0.8f, 0.2f, 1.0f}, same[4] = {0, 0.5f, 0.5f, 1.0f}, over[2] = {-0.5f, 1.5f}, odd[3] = {0, 0.5f, 1.0f};
    DWORD token = gp_start(); int n = 5, k; float got[8];
    GPOBJ image = 0, g = 0, pen = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(24, 24, 0, ARGB, 0, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreatePen1(0xffff0000, 0x41200000 /* 10 */, 2, &pen);
    say("fresh "); say_status(GdipGetPenCompoundCount(pen, &n)); say(" "); say_dec(n); say(" "); say_status(GdipGetPenCompoundArray(pen, got, 0)); say(" "); say_status(GdipGetPenCompoundArray(pen, got, 2)); end_line();
    try_set(pen, "two", two, 4); try_set(pen, "one", one, 2); try_set(pen, "three", three, 6);
    try_set(pen, "back", back, 4); try_set(pen, "same", same, 4); try_set(pen, "over", over, 2); try_set(pen, "odd", odd, 3);
    try_set(pen, "zero", two, 0); try_set(pen, "neg", two, -1); try_set(pen, "null", 0, 2);
    say("short "); say_status(GdipGetPenCompoundArray(pen, got, 1)); say(" "); say_status(GdipGetPenCompoundArray(pen, got, 9)); say(" "); say_status(GdipGetPenCompoundArray(pen, 0, 2)); say(" "); say_status(GdipGetPenCompoundCount(pen, 0)); say(" "); say_status(GdipGetPenCompoundCount(0, &n)); end_line();
    {
        static const float mid[4] = {0.0f, 0.15f, 0.35f, 1.0f}, thin[4] = {0.5f, 0.5f, 0.6f, 0.6f}, band[2] = {0.2f, 0.7f};
        static DWORD bits[2] = {0x7fc00000, 0x3f800000}, low[2] = {0x00000000, 0x7fc00000};
        GPOBJ copy = 0; int n = 9; float got[8] = {9, 9, 9, 9, 9, 9, 9, 9};
        try_set(pen, "nan", (const float *)bits, 2); try_set(pen, "nan2", (const float *)low, 2); try_set(pen, "thin", thin, 4);
        GdipSetPenCompoundArray(pen, mid, 4);
        say("get1 "); say_status(GdipGetPenCompoundArray(pen, got, 1)); say(" "); say_hex(*(DWORD *)&got[0]); say(" "); say_hex(*(DWORD *)&got[1]); end_line();
        say("get-1 "); say_status(GdipGetPenCompoundArray(pen, got, -1)); say(" "); say_status(GdipGetPenCompoundArray(pen, got, 0)); say(" "); say_status(GdipGetPenCompoundArray(pen, got, 5)); end_line();
        say("clone "); say_status(GdipClonePen(pen, &copy)); GdipGetPenCompoundCount(copy, &n); say(" "); say_dec(n); end_line();
        GdipSetPenCompoundArray(pen, band, 2);
        GdipSetPenWidth(pen, 1.5f);
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 3, 12, 20, 12)); picture("a", image);
        GdipSetPenWidth(pen, 1.6f);
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 3, 12, 20, 12)); picture("b", image);
        GdipSetPenWidth(pen, 3.0f);
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 3, 12, 20, 12)); picture("c", image);
        GdipSetPenWidth(pen, 10.0f);
        GdipSetSmoothingMode(g, 4);
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 3, 12, 20, 12));
        for (n = 5; n < 19; n++) { DWORD c = 0; GdipBitmapGetPixel(image, 10, n, &c); say_hex(c); say(" "); } end_line();
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 12, 3, 12, 20));
        for (n = 5; n < 19; n++) { DWORD c = 0; GdipBitmapGetPixel(image, n, 10, &c); say_hex(c); say(" "); } end_line();
        GdipSetSmoothingMode(g, 0);
        GdipScaleWorldTransform(g, 2.0f, 2.0f, 0);
        GdipSetPenWidth(pen, 5.0f);
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 1, 6, 10, 6)); picture("s", image);
        GdipResetWorldTransform(g);
        GdipSetPenWidth(pen, 10.0f);
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 3, 5, 20, 17)); picture("o", image);
        GdipSetPenDashStyle(pen, 1);
        GdipGraphicsClear(g, 0xff000000); say_status(GdipDrawLineI(g, pen, 0, 12, 23, 12)); picture("t", image);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
