#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipDrawLine(GPOBJ g, GPOBJ pen, REAL x0, REAL y0, REAL x1, REAL y1);
int _fltused = 1;
static DWORD a[48 * 40], b[48 * 40];
static DWORD bits(float f) { union { float f; DWORD d; } u; u.f = f; return u.d; }
static void draw(DWORD *px, float sx, float sy, float width, float x0, float y0, float x1, float y1) {
    GPOBJ image = 0, g = 0, pen = 0; int i;
    for (i = 0; i < 48 * 40; i++) px[i] = 0;
    GdipCreateBitmapFromScan0(48, 40, 192, 0x26200a, px, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipScaleWorldTransform(g, bits(sx), bits(sy), 0);
    GdipCreatePen1(0xff000000u, bits(width), 0, &pen);
    GdipDrawLine(g, pen, bits(x0), bits(y0), bits(x1), bits(y1));
    GdipDeletePen(pen); GdipDeleteGraphics(g); GdipDisposeImage(image);
}
static const float LINES[8][4] = {{2, 3, 20, 3}, {4, 2, 4, 18}, {1, 1, 18, 11}, {17, 2, 3, 15}, {2.5f, 3.25f, 13.75f, 9.5f}, {5, 5, 9, 19}, {3, 10, 22, 12}, {6, 6, 6.5f, 6}};
static const float SCALES[6][2] = {{2, 2}, {1.5f, 1.5f}, {0.5f, 0.5f}, {3, 3}, {1.25f, 1.25f}, {2, 1}};
static const float WIDTHS[5] = {1, 2, 3, 5, 0};
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int s, w, l, i, diff;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (s = 0; s < 6; s++) for (w = 0; w < 5; w++) {
        say_dec((DWORD)s); say(" "); say_dec((DWORD)w);
        for (l = 0; l < 8; l++) {
            float sx = SCALES[s][0], sy = SCALES[s][1], width = WIDTHS[w];
            const float *p = LINES[l];
            draw(a, sx, sy, width, p[0], p[1], p[2], p[3]);
            draw(b, 1, 1, width == 0 ? 0 : width * (sx < sy ? sx : sy), p[0] * sx, p[1] * sy, p[2] * sx, p[3] * sy);
            diff = 0;
            for (i = 0; i < 48 * 40; i++) diff += a[i] != b[i];
            say(" "); say_dec((DWORD)diff);
        }
        end_line();
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
