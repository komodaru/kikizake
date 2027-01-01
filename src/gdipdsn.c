/* 点線の画素を、区間ごとの実線の画素の和と比べる。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, DWORD width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipDrawLine(GPOBJ g, GPOBJ p, DWORD a, DWORD b, DWORD c, DWORD d);
IMPORT DWORD WINAPI GdipSetPenDashStyle(GPOBJ pen, int style);
int _fltused;
static DWORD pixels[4096], other[4096];
static GPOBJ image, g, image2, g2;
static DWORD bits(float f) { union { float f; DWORD d; } u; u.f = f; return u.d; }
static float root(float v) { float r = v > 1 ? v : 1; int i; for (i = 0; i < 30; i++) r = (r + v / r) * 0.5f; return r; }

void entry(void) {
    DWORD token = gp_start();
    static const float W[3] = {1.0f, 0.5f, 1.5f};
    static const float L[8][4] = {{2, 10, 60, 10}, {10, 2, 10, 60}, {2, 2, 60, 40}, {60, 10, 2, 10}, {2.25f, 10.5f, 60.75f, 31.25f}, {50, 60, 10, 3}, {2, 2, 60, 60}, {2.75f, 10, 12, 10}};
    int w, st, k, i, x;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(64, 64, 256, ARGB, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetSmoothingMode(g, 3);
    for (w = 0; w < 3; w++) for (st = 1; st < 5; st += 3) for (k = 0; k < 8; k++) {
        GPOBJ pen = 0;
        int steep;
        float dx = L[k][2] - L[k][0], dy = L[k][3] - L[k][1];
        steep = (dy < 0 ? -dy : dy) > (dx < 0 ? -dx : dx);
        GdipCreatePen1(0xffffffff, bits(W[w]), 2, &pen);
        for (i = 0; i < 2; i++) {
            if (i) GdipSetPenDashStyle(pen, st);
            GdipDrawLine(g, pen, bits(L[k][0]), bits(L[k][1]), bits(L[k][2]), bits(L[k][3]));
            say("w"); say_dec(w); say(" s"); say_dec(st); say(" l"); say_dec(k); say(" "); say_dec(i); say(" ");
            for (x = 0; x < 64; x++) {
                int major = (steep ? dy : dx) < 0 ? 63 - x : x, j, found = -1;
                for (j = 0; j < 64; j++) if (pixels[steep ? major * 64 + j : j * 64 + major] >> 24) found = j;
                if (found >= 0) { say_dec(major); say(","); say_dec(found); say(";"); }
            }
            end_line();
            for (x = 0; x < 4096; x++) pixels[x] = 0;
        }
        GdipDeletePen(pen);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
