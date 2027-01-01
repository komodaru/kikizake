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
    static const float W[4] = {1.0f, 2.0f, 3.0f, 5.0f};
    static const float L[8][4] = {{2, 10, 60, 10}, {10, 2, 10, 60}, {2, 2, 60, 40}, {60, 10, 2, 10}, {3, 5, 57, 50}, {2.25f, 10.5f, 60.75f, 31.25f}, {50, 60, 10, 3}, {2, 2, 60, 60}};
    static const float ON[5][6] = {{0}, {3, 1}, {1, 1}, {3, 1, 1, 1}, {3, 1, 1, 1, 1, 1}};
    static const int N[5] = {0, 2, 2, 4, 6};
    int w, st, k, i, x;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(64, 64, 256, ARGB, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreateBitmapFromScan0(64, 64, 256, ARGB, (PIXEL_BYTE *)other, &image2);
    GdipGetImageGraphicsContext(image2, &g2);
    GdipSetSmoothingMode(g, 3);
    GdipSetSmoothingMode(g2, 3);
    for (w = 0; w < 4; w++) for (st = 1; st < 5; st++) for (k = 0; k < 8; k++) {
        GPOBJ pen = 0, solid = 0;
        float dx = L[k][2] - L[k][0], dy = L[k][3] - L[k][1], len = root(dx * dx + dy * dy), at = 0;
        int differ = 0, dashed = 0, unioned = 0;
        GdipCreatePen1(0xffffffff, bits(W[w]), 2, &pen);
        GdipCreatePen1(0xffffffff, bits(W[w]), 2, &solid);
        GdipSetPenDashStyle(pen, st);
        GdipDrawLine(g, pen, bits(L[k][0]), bits(L[k][1]), bits(L[k][2]), bits(L[k][3]));
        for (i = 0; at < len; i++) {
            float next = at + ON[st][i % N[st]] * W[w], end = next < len ? next : len;
            if (i % 2 == 0) GdipDrawLine(g2, solid, bits(L[k][0] + dx * at / len), bits(L[k][1] + dy * at / len), bits(L[k][0] + dx * end / len), bits(L[k][1] + dy * end / len));
            at = next;
        }
        for (x = 0; x < 4096; x++) {
            int a = pixels[x] >> 24 != 0, b = other[x] >> 24 != 0;
            dashed += a; unioned += b; differ += a != b;
            pixels[x] = 0; other[x] = 0;
        }
        say("w"); say_dec(w); say(" s"); say_dec(st); say(" l"); say_dec(k); say(" "); say_dec(differ); say(" "); say_dec(dashed); say(" "); say_dec(unioned); end_line();
        GdipDeletePen(pen); GdipDeletePen(solid);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
