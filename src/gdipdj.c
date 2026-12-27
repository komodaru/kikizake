#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
// GdipDrawImage・I・Rect・RectI の画素。模様の絵 (7×5) を 24×16 の絵に描き、画素の全体のハッシュを出す。
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImage(GPOBJ g, GPOBJ image, REAL x, REAL y);
IMPORT DWORD WINAPI GdipDrawImageI(GPOBJ g, GPOBJ image, int x, int y);
IMPORT DWORD WINAPI GdipDrawImageRect(GPOBJ g, GPOBJ image, REAL x, REAL y, REAL width, REAL height);
IMPORT DWORD WINAPI GdipDrawImageRectI(GPOBJ g, GPOBJ image, int x, int y, int width, int height);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetCompositingMode(GPOBJ g, int mode);

static DWORD source[1024], canvas[2048];

void entry(void) {
    static const int SOURCES[8] = {3, 5, 7, 10, 11, 37, 100, 640};
    static const int DESTS[24] = {1, 2, 3, 6, 7, 9, 10, 11, 13, 14, 15, 20, 22, 25, 30, 33, 49, 70, 99, 150, 333, 700, 1000, 1500};
    DWORD token; int s, d, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (i = 0; i < 1024; i++) source[i] = 0xff000000u | (DWORD)i;
    for (s = 0; s < 8; s++) for (d = 0; d < 24; d++) {
        GPOBJ from = 0, image = 0, g = 0;
        for (i = 0; i < 2048; i++) canvas[i] = 0;
        GdipCreateBitmapFromScan0(SOURCES[s], 1, 4096, 0x26200a, (PIXEL_BYTE *)source, &from);
        GdipCreateBitmapFromScan0(2048, 1, 8192, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetInterpolationMode(g, 5);
        GdipDrawImageRectI(g, from, 0, 0, DESTS[d], 1);
        GdipDeleteGraphics(g);
        say("s "); say_hex((DWORD)SOURCES[s]); say(" "); say_hex((DWORD)DESTS[d]);
        for (i = 0; i < DESTS[d]; i++) { say(" "); say_hex(canvas[i]); }
        end_line();
        GdipDisposeImage(from); GdipDisposeImage(image);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
