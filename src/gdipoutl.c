#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int x0, int y0, int x1, int y1);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int unit);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ g, REAL scale);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
static DWORD pixels[1024];
static GPOBJ g, image;
IMPORT DWORD WINAPI GdipCreateMatrix2(DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD c, GPOBJ *b);
IMPORT DWORD WINAPI GdipFillPolygon(GPOBJ g, GPOBJ b, const void *p, int n, int mode);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ b);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD c, DWORD w, int u, GPOBJ *p);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ p);
IMPORT DWORD WINAPI GdipDrawPolygonI(GPOBJ g, GPOBJ p, const int *pts, int n);
IMPORT DWORD WINAPI GdipDrawLinesI(GPOBJ g, GPOBJ p, const int *pts, int n);
IMPORT DWORD WINAPI GdipDrawRectangleI(GPOBJ g, GPOBJ p, int x, int y, int w, int h);
static const int PTS[60][10] = {{20, 12, 9, 5, 6, 22, 1, 11, 17, 15}, {3, 11, 18, 20, 23, 2, 24, 13, 6, 23}, {24, 14, 6, 6, 8, 2, 4, 5, 17, 19}, {25, 23, 13, 26, 24, 4, 10, 7, 22, 8}, {26, 14, 3, 25, 9, 7, 13, 9, 11, 26}, {7, 23, 1, 14, 2, 13, 16, 5, 1, 8}, {24, 4, 20, 1, 4, 25, 19, 7, 7, 11}, {3, 5, 18, 1, 17, 3, 19, 16, 18, 7}, {3, 13, 7, 21, 25, 3, 23, 19, 5, 6}, {24, 2, 2, 9, 18, 22, 20, 5, 24, 9}, {19, 2, 4, 23, 13, 8, 6, 20, 17, 2}, {12, 22, 17, 19, 19, 25, 23, 3, 12, 4}, {12, 15, 7, 13, 7, 19, 24, 1, 13, 26}, {11, 1, 14, 4, 7, 8, 15, 9, 11, 3}, {21, 10, 4, 17, 26, 2, 1, 13, 25, 18}, {16, 12, 23, 25, 8, 19, 24, 3, 14, 21}, {4, 25, 13, 17, 12, 18, 12, 5, 22, 10}, {23, 9, 1, 2, 26, 6, 9, 6, 4, 20}, {1, 2, 2, 15, 7, 26, 13, 10, 20, 1}, {10, 5, 16, 18, 9, 5, 3, 24, 18, 10}, {4, 3, 14, 15, 5, 23, 18, 25, 26, 13}, {26, 6, 22, 23, 9, 25, 20, 20, 16, 12}, {2, 9, 17, 5, 6, 26, 21, 3, 6, 25}, {1, 7, 6, 16, 15, 19, 18, 18, 13, 3}, {18, 16, 19, 9, 18, 3, 21, 1, 19, 19}, {18, 10, 17, 17, 18, 21, 26, 3, 21, 19}, {10, 3, 24, 8, 24, 5, 4, 4, 23, 16}, {2, 16, 21, 24, 2, 22, 20, 1, 12, 8}, {8, 12, 24, 19, 20, 16, 8, 2, 20, 20}, {20, 2, 22, 14, 14, 19, 3, 3, 7, 2}, {25, 6, 3, 3, 1, 12, 20, 16, 18, 18}, {1, 23, 25, 3, 11, 3, 26, 11, 1, 15}, {19, 5, 13, 16, 5, 4, 12, 22, 8, 15}, {7, 8, 4, 4, 2, 4, 3, 21, 3, 12}, {24, 1, 15, 21, 17, 7, 12, 21, 3, 8}, {9, 25, 17, 22, 7, 1, 15, 9, 20, 1}, {17, 26, 14, 2, 9, 16, 11, 20, 8, 21}, {22, 9, 5, 10, 2, 26, 6, 12, 26, 13}, {10, 4, 1, 11, 15, 8, 14, 20, 11, 16}, {12, 13, 14, 7, 3, 9, 10, 15, 15, 20}, {15, 15, 13, 6, 11, 13, 2, 11, 3, 6}, {18, 1, 7, 7, 23, 12, 22, 5, 21, 3}, {15, 20, 20, 25, 22, 24, 13, 7, 23, 18}, {3, 1, 22, 18, 14, 16, 8, 24, 11, 25}, {17, 4, 15, 23, 1, 10, 18, 7, 3, 8}, {11, 2, 3, 5, 11, 6, 23, 4, 17, 26}, {21, 13, 13, 19, 17, 5, 17, 23, 12, 12}, {7, 11, 13, 19, 6, 26, 20, 25, 6, 19}, {1, 10, 22, 1, 9, 16, 17, 25, 22, 14}, {9, 10, 5, 17, 15, 16, 22, 8, 6, 11}, {24, 22, 12, 24, 20, 2, 18, 9, 12, 1}, {6, 18, 25, 22, 25, 4, 15, 5, 11, 7}, {18, 5, 14, 7, 17, 7, 22, 19, 14, 1}, {2, 25, 23, 12, 16, 12, 2, 12, 26, 26}, {15, 14, 21, 24, 7, 18, 4, 6, 19, 3}, {9, 8, 25, 16, 17, 6, 25, 17, 1, 22}, {11, 22, 8, 6, 1, 2, 23, 19, 19, 7}, {11, 10, 23, 5, 11, 10, 13, 2, 3, 13}, {15, 15, 23, 2, 11, 6, 5, 19, 23, 7}, {22, 26, 17, 19, 13, 25, 26, 17, 5, 13}};
static const int COUNTS[60] = {4, 5, 4, 3, 5, 3, 4, 3, 4, 5, 5, 5, 5, 5, 4, 4, 3, 3, 3, 4, 5, 5, 3, 3, 3, 4, 5, 4, 4, 3, 5, 4, 4, 3, 3, 3, 3, 3, 3, 5, 5, 4, 4, 4, 5, 3, 4, 4, 3, 3, 3, 5, 5, 5, 4, 4, 5, 5, 3, 5};
void entry(void) {
    DWORD token = gp_start();
    static const DWORD WIDTHS[4] = {0, 0x3f800000, 0x40000000, 0x40400000};
    DWORD k, w, m, kind;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    for (k = 0; k < 60; k++) for (kind = 0; kind < 3; kind++) for (w = 0; w < 4; w++) for (m = 0; m < 2; m++) {
        GPOBJ pen = 0;
        DWORD sum = 2166136261u;
        int i, x, y;
        DWORD st;
        GdipCreatePen1(k & 1 ? 0x80ffffff : 0xffffffff, WIDTHS[w], 0, &pen);
        GdipSetSmoothingMode(g, m == 0 ? 3 : 4);
        for (i = 0; i < 1024; i++) pixels[i] = 0;
        if (kind == 0) st = GdipDrawPolygonI(g, pen, PTS[k], COUNTS[k]);
        else if (kind == 1) st = GdipDrawLinesI(g, pen, PTS[k], COUNTS[k]);
        else st = GdipDrawRectangleI(g, pen, PTS[k][0], PTS[k][1], PTS[k][2], PTS[k][3]);
        say("r "); say_hex(k << 12 | kind << 8 | w << 4 | m); say(" "); say_hex(st);
        for (i = 0; i < 1024; i++) sum = (sum ^ pixels[i]) * 16777619u;
        say(" "); say_hex(sum);
        for (y = 0; y < 32; y++) { DWORD bits = 0; for (x = 0; x < 32; x++) if (pixels[y * 32 + x] >> 24) bits |= 1u << x; say(" "); say_hex(bits); }
        end_line();
        GdipDeletePen(pen);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
