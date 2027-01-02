#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawRectangle(GPOBJ g, GPOBJ pen, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipCreatePath(int mode, GPOBJ *path);
IMPORT DWORD WINAPI GdipAddPathRectangle(GPOBJ path, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipFillPath(GPOBJ g, GPOBJ brush, GPOBJ path);
IMPORT DWORD WINAPI GdipDeletePath(GPOBJ path);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
int _fltused = 1;
static DWORD a[48 * 40], b[48 * 40];
static DWORD bits(float f) { union { float f; DWORD d; } u; u.f = f; return u.d; }
static void draw(DWORD *px, int how, float width, float x, float y, float w, float h, int smooth) {
    GPOBJ image = 0, g = 0, pen = 0, brush = 0, path = 0; int i; float r = width / 2;
    for (i = 0; i < 48 * 40; i++) px[i] = 0;
    GdipCreateBitmapFromScan0(48, 40, 192, 0x26200a, px, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetSmoothingMode(g, smooth);
    if (how == 0) { GdipCreatePen1(0xff000000u, bits(width), 2, &pen); GdipDrawRectangle(g, pen, bits(x), bits(y), bits(w), bits(h)); GdipDeletePen(pen); }
    else {
        GdipCreateSolidFill(0xff000000u, &brush);
        GdipCreatePath(0, &path);
        GdipAddPathRectangle(path, bits(x - r), bits(y - r), bits(w + width), bits(h + width));
        if (w > width && h > width) GdipAddPathRectangle(path, bits(x + r), bits(y + r), bits(w - width), bits(h - width));
        GdipFillPath(g, brush, path);
        GdipDeletePath(path);
    }
    GdipDeleteGraphics(g); GdipDisposeImage(image);
}
static const float RECTS[8][4] = {{5, 5, 20, 15}, {4.5f, 6.25f, 22.75f, 13.5f}, {3, 3, 2, 10}, {10, 8, 30, 1}, {2.3f, 2.7f, 9.1f, 9.9f}, {6, 6, 8, 8}, {1, 1, 40, 30}, {12.5f, 12.5f, 5, 5}};
static const float WIDTHS[7] = {1.75f, 2, 2.5f, 3, 4, 5, 10};
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int w, r, i, s;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (s = 0; s < 2; s++) for (w = 0; w < 7; w++) {
        say_dec((DWORD)s); say(" "); say_dec((DWORD)w);
        for (r = 0; r < 8; r++) {
            const float *p = RECTS[r]; int diff = 0, on = 0;
            draw(a, 0, WIDTHS[w], p[0], p[1], p[2], p[3], s * 4);
            draw(b, 1, WIDTHS[w], p[0], p[1], p[2], p[3], s * 4);
            for (i = 0; i < 48 * 40; i++) { diff += a[i] != b[i]; on += a[i] != 0; }
            say(" "); say_dec((DWORD)diff); say("/"); say_dec((DWORD)on);
        }
        end_line();
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
