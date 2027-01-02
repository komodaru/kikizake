/* ビューポートと窓の原点をずらした DC への GDI+ の描画の画素を書く。 */
#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateFromHDC(void *dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT void *WINAPI CreateCompatibleDC(void *dc);
IMPORT void *WINAPI CreateDIBSection(void *dc, const void *info, DWORD usage, void **bits, void *section, DWORD offset);
IMPORT void *WINAPI SelectObject(void *dc, void *object);
IMPORT int WINAPI SetViewportOrgEx(void *dc, int x, int y, void *old);
IMPORT int WINAPI SetWindowOrgEx(void *dc, int x, int y, void *old);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int a, int b, int c, int d);
IMPORT DWORD WINAPI GdipGetVisibleClipBoundsI(GPOBJ g, int *rect);
static void row(DWORD *px, int y) {
    static const char digits[] = "0123456789abcdef";
    char line[33]; int x;
    for (x = 0; x < 32; x++) line[x] = digits[px[y * 32 + x] >> 4 & 15];
    line[32] = 0; say(line); end_line();
}
void entry(void) {
    DWORD token = gp_start(), info[11], s, s2;
    void *bits, *bitmap, *dc;
    int i, k, y, rect[4];
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 11; i++) info[i] = 0;
    info[0] = 40; info[1] = 32; info[2] = (DWORD)-24; info[3] = 1 | 32 << 16;
    for (k = 0; k < 6; k++) {
        GPOBJ g = 0, brush = 0, pen = 0;
        dc = CreateCompatibleDC(0);
        bitmap = CreateDIBSection(0, info, 0, &bits, 0, 0);
        SelectObject(dc, bitmap);
        for (i = 0; i < 32 * 24; i++) ((DWORD *)bits)[i] = 0x00202020;
        if (k == 1) SetViewportOrgEx(dc, 5, 3, 0);
        if (k == 2) SetWindowOrgEx(dc, 5, 3, 0);
        if (k == 3) SetViewportOrgEx(dc, -4, -2, 0);
        s = GdipCreateFromHDC(dc, &g);
        if (k == 4) SetViewportOrgEx(dc, 5, 3, 0);
        if (k == 5) { SetViewportOrgEx(dc, 7, 1, 0); SetWindowOrgEx(dc, 2, -3, 0); }
        GdipCreateSolidFill(0xff408040, &brush);
        s2 = GdipFillRectangleI(g, brush, 2, 2, 10, 6);
        GdipCreatePen1(0xffff8000u, 0x3f800000, 2, &pen);
        GdipDrawLineI(g, pen, 0, 12, 25, 20);
        GdipGetVisibleClipBoundsI(g, rect);
        say("org "); say_dec((DWORD)k); say(" "); say_dec(s); say(" "); say_dec(s2);
        for (i = 0; i < 4; i++) { say(" "); say_dec((DWORD)rect[i]); }
        end_line();
        GdipDeleteGraphics(g);
        for (y = 0; y < 24; y++) row((DWORD *)bits, y);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
