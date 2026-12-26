#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawLine(GPOBJ g, GPOBJ pen, REAL x0, REAL y0, REAL x1, REAL y1);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
static DWORD pixels[1024], first[1024];
static GPOBJ g, image;
int _fltused = 0;
static float F(DWORD b) { union { DWORD d; float f; } u; u.d = b; return u.f; }
static DWORD B(float f) { union { DWORD d; float f; } u; u.f = f; return u.d; }
static void draw(GPOBJ pen, float x0, float y0, float x1, float y1) {
    int i;
    for (i = 0; i < 1024; i++) pixels[i] = 0;
    GdipDrawLine(g, pen, (REAL)B(x0), (REAL)B(y0), (REAL)B(x1), (REAL)B(y1));
}
void entry(void) {
    DWORD token = gp_start();
    static const int LINES[10][4] = {{0,0,6,5},{6,5,0,0},{0,3,7,3},{3,0,3,7},{1,1,7,7},{0,6,7,0},{0,0,7,2},{2,0,4,7},{1,5,6,4},{0,0,1,1}};
    static const float SCALES[7][2] = {{2,2},{3,3},{1.5f,1.5f},{0.5f,0.5f},{2,1},{1,2},{4,4}};
    static const float WIDTHS[3] = {1, 2, 0.5f};
    static const int MODES[2] = {3, 4};
    DWORD s, w, m, n;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    for (s = 0; s < 7; s++) for (w = 0; w < 3; w++) for (m = 0; m < 2; m++) {
        DWORD bad = 0, badw = 0, pixbad = 0;
        GPOBJ pen = 0, wide = 0;
        float sx = SCALES[s][0], sy = SCALES[s][1];
        GdipSetSmoothingMode(g, MODES[m]);
        GdipCreatePen1(0xffffffff, (REAL)B(WIDTHS[w]), 0, &pen);
        GdipCreatePen1(0xffffffff, (REAL)B(WIDTHS[w] * sx), 0, &wide);
        for (n = 0; n < 10; n++) {
            int i, d = 0;
            float x0 = LINES[n][0], y0 = LINES[n][1], x1 = LINES[n][2], y1 = LINES[n][3];
            GdipResetWorldTransform(g);
            GdipScaleWorldTransform(g, (REAL)B(sx), (REAL)B(sy), 0);
            draw(pen, x0, y0, x1, y1);
            for (i = 0; i < 1024; i++) first[i] = pixels[i];
            GdipResetWorldTransform(g);
            draw(wide, x0 * sx, y0 * sy, x1 * sx, y1 * sy);
            for (i = 0; i < 1024; i++) if (pixels[i] != first[i]) d++;
            if (d) { bad++; pixbad += d; }
        }
        say("s"); say(" "); say_hex(s); say(" "); say_hex(w); say(" "); say_hex(m); say(" "); say_hex(bad); say(" "); say_hex(pixbad); end_line();
        GdipDeletePen(pen); GdipDeletePen(wide);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
