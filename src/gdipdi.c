#include "gdiplus.h"
#include "gdipfam.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageI(GPOBJ g, GPOBJ image, int x, int y);
IMPORT DWORD WINAPI GdipDrawImageRectI(GPOBJ g, GPOBJ image, int x, int y, int width, int height);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetPixelOffsetMode(GPOBJ g, int mode);

static DWORD source[4 * 3], canvas[16 * 12];

void entry(void) {
    static const int MODES[6] = {0, 3, 5, 4, 6, 7};
    static const int SIZES[6][2] = {{0, 0}, {4, 3}, {8, 6}, {12, 9}, {2, 2}, {7, 5}};
    DWORD token; int m, s, o, i;
    GPOBJ picture = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (i = 0; i < 12; i++) source[i] = 0xff000000u | (DWORD)(i * 97 + 31) % 256 << 16 | (DWORD)(i * 59 + 101) % 256 << 8 | (DWORD)(i * 143 + 7) % 256;
    source[5] = 0x80ff0000u; source[6] = 0x00123456u;
    GdipCreateBitmapFromScan0(4, 3, 16, 0x26200a, (PIXEL_BYTE *)source, &picture);
    for (m = 0; m < 6; m++) for (s = 0; s < 6; s++) for (o = 0; o < 2; o++) {
        GPOBJ image = 0, g = 0;
        DWORD st, st2 = 0;
        for (i = 0; i < 192; i++) canvas[i] = 0xff204060u + (DWORD)i;
        GdipCreateBitmapFromScan0(16, 12, 64, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetInterpolationMode(g, MODES[m]);
        GdipSetPixelOffsetMode(g, o ? 2 : 0);
        if (s == 0) st = GdipDrawImageI(g, picture, 2, 2);
        else st = GdipDrawImageRectI(g, picture, 2, 2, SIZES[s][0], SIZES[s][1]);
        GdipDeleteGraphics(g);
        say("d "); say_hex((DWORD)(m << 8 | s << 4 | o)); say(" "); say_status(st); say(" "); say_status(st2); end_line();
        for (i = 0; i < 192; i++) { say_hex(canvas[i]); say(" "); if (i % 16 == 15) end_line(); }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
