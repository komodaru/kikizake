#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageRectRectI(GPOBJ g, GPOBJ image, int dx, int dy, int dw, int dh, int sx, int sy, int sw, int sh, int unit, GPOBJ attributes, void *callback, void *data);
IMPORT DWORD WINAPI GdipCreateImageAttributes(GPOBJ *made);
IMPORT DWORD WINAPI GdipDisposeImageAttributes(GPOBJ attributes);
IMPORT DWORD WINAPI GdipSetImageAttributesColorMatrix(GPOBJ attributes, int type, int enable, const DWORD *matrix, const DWORD *gray, int flags);
static const DWORD ZERO[25] = {0};
static const DWORD MATS[6][25] = {
    {0x3f800000,0,0,0,0, 0,0x3f800000,0,0,0, 0,0,0x3f800000,0,0, 0,0,0,0x3f800000,0, 0,0,0,0,0x3f800000},
    {0x3f800000,0,0,0,0, 0,0x3f800000,0,0,0, 0,0,0x3f800000,0,0, 0,0,0,0x3f000000,0, 0,0,0,0,0x3f800000},
    {0x3f000000,0,0,0,0, 0,0x3e800000,0,0,0, 0,0,0x3e000000,0,0, 0,0,0,0x3f800000,0, 0x3e800000,0x3e000000,0x3d800000,0,0x3f800000},
    {0,0,0,0,0, 0,0,0,0,0, 0,0,0,0,0, 0x3f800000,0,0,0,0, 0,0,0,0x3f800000,0x3f800000},
    {0x3f800000,0,0,0x3f800000,0, 0,0x3f800000,0,0,0, 0,0,0x3f800000,0,0, 0,0,0,0,0, 0,0,0,0x3e800000,0x3f800000},
    {0x3f000000,0,0,0,0, 0x3e800000,0,0,0,0, 0x3e000000,0,0,0,0, 0,0,0,0x3f800000,0, 0,0,0,0,0x3f800000},
};
static DWORD source[16], canvas[16];
void entry(void) {
    static const DWORD PIXELS[10] = {0xff404040, 0x80c0c0c0, 0x40000000, 0x01808080, 0x00404040, 0xfe101010, 0x7f909090, 0xc0ffffff, 0x20202020, 0xff000000};
    DWORD token; int w, i, f;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (w = 0; w < 6; w++) for (f = 0; f < 2; f++) {
        GPOBJ from = 0, image = 0, g = 0, a = 0;
        for (i = 0; i < 10; i++) { source[i] = PIXELS[i]; canvas[i] = 0; }
        GdipCreateBitmapFromScan0(10, 1, 40, 0x26200a, (PIXEL_BYTE *)source, &from);
        GdipCreateBitmapFromScan0(10, 1, 40, f ? 0x26200a : 0xe200b, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipCreateImageAttributes(&a);
        GdipSetImageAttributesColorMatrix(a, 0, 1, ZERO, MATS[w], 2);
        GdipDrawImageRectRectI(g, from, 0, 0, 10, 1, 0, 0, 10, 1, 2, a, 0, 0);
        say_hex((DWORD)(w << 4 | f));
        for (i = 0; i < 10; i++) { say(" "); say_hex(canvas[i]); }
        end_line();
        GdipDisposeImageAttributes(a);
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        GdipDisposeImage(from);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
