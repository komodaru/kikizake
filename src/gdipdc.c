#include "gdiplus.h"
#include "gdipshow.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFromHDC(void *dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *brush);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int x0, int y0, int x1, int y1);
IMPORT void *WINAPI CreateCompatibleDC(void *dc);
IMPORT void *WINAPI CreateDIBSection(void *dc, const void *info, DWORD usage, void **bits, void *section, DWORD offset);
IMPORT void *WINAPI SelectObject(void *dc, void *object);
static DWORD mine[32 * 32];
void entry(void) {
    static const DWORD BACKS[4] = {0, 0x00336699, 0xff336699, 0x80336699};
    static const DWORD COLORS[4] = {0xffff0000, 0x80ff0000, 0x01ff0000, 0x00ff0000};
    DWORD token; int b, c, i, k;
    void *dc, *bits, *bitmap;
    DWORD info[11];
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (i = 0; i < 11; i++) info[i] = 0;
    info[0] = 40; info[1] = 32; info[2] = (DWORD)-32; info[3] = 1 | 32 << 16;
    dc = CreateCompatibleDC(0);
    bitmap = CreateDIBSection(0, info, 0, &bits, 0, 0);
    SelectObject(dc, bitmap);
    for (b = 0; b < 4; b++) for (c = 0; c < 4; c++) for (k = 0; k < 2; k++) {
        GPOBJ g = 0, image = 0, brush = 0, pen = 0;
        DWORD st = 0, st2 = 0;
        DWORD *px = (DWORD *)bits;
        for (i = 0; i < 1024; i++) px[i] = mine[i] = BACKS[b] + (i % 7) * 0x010203;
        GdipCreateSolidFill(COLORS[c], &brush);
        GdipCreatePen1(COLORS[c], 0x3f800000, 0, &pen);
        st = GdipCreateFromHDC(dc, &g);
        if (k == 0) st2 = GdipFillRectangleI(g, brush, 3, 3, 20, 10);
        else st2 = GdipDrawLineI(g, pen, 1, 2, 28, 17);
        GdipDeleteGraphics(g);
        GdipCreateBitmapFromScan0(32, 32, 128, 0x22009, (PIXEL_BYTE *)mine, &image);
        GdipGetImageGraphicsContext(image, &g);
        if (k == 0) GdipFillRectangleI(g, brush, 3, 3, 20, 10);
        else GdipDrawLineI(g, pen, 1, 2, 28, 17);
        GdipDeleteGraphics(g);
        {
            int same = 1, same24 = 1;
            for (i = 0; i < 1024; i++) { if (px[i] != mine[i]) same = 0; if ((px[i] & 0xffffff) != (mine[i] & 0xffffff)) same24 = 0; }
            say("r "); say_hex(b << 8 | c << 4 | k); say(" "); say_status(st); say(" "); say_status(st2); say(" "); say_dec(same); say_dec(same24);
            say(" "); say_hex(px[4 * 32 + 4]); say(" "); say_hex(px[4 * 32 + 30]); say(" "); say_hex(mine[4 * 32 + 4]); say(" "); say_hex(px[2 * 32 + 1]); say(" "); say_hex(mine[2 * 32 + 1]); end_line();
        }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
