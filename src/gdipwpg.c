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
IMPORT DWORD WINAPI GdipDrawPolygon(GPOBJ g, GPOBJ pen, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipDrawLines(GPOBJ g, GPOBJ pen, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipAddPathPolygon(GPOBJ path, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipAddPathLine2(GPOBJ path, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipWidenPath(GPOBJ path, GPOBJ pen, GPOBJ matrix, REAL flatness);
IMPORT DWORD WINAPI GdipSetPathFillMode(GPOBJ path, int mode);
IMPORT DWORD WINAPI GdipGetPointCount(GPOBJ path, int *n);
IMPORT DWORD WINAPI GdipGetPathPoints(GPOBJ path, REAL *pts, int n);
IMPORT DWORD WINAPI GdipGetPathTypes(GPOBJ path, unsigned char *types, int n);
static const float SHAPES[6][13] = {{3, 5, 5, 35, 8, 12, 30}, {4, 6, 6, 34, 9, 30, 28, 8, 31}, {5, 20, 4, 36, 16, 30, 33, 12, 32, 5, 14}, {6, 5, 5, 22, 5, 22, 18, 36, 18, 36, 32, 5, 32}, {3, 4, 20, 40, 14, 40, 24}, {4, 8.5f, 7.25f, 31.75f, 9.5f, 28, 30.25f, 10, 26}};
static float root(float v) { float r; __asm__ volatile("fsqrt" : "=t"(r) : "0"(v)); return r; }
/* 角の継ぎ方を留め継ぎとした枠の点。side は外 (1) と内 (-1)。 */
static void miter(const float *s, int n, float r, float side, DWORD *to) {
    int i;
    for (i = 0; i < n; i++) {
        const float *p = s + 2 * i, *a = s + 2 * ((i + n - 1) % n), *c = s + 2 * ((i + 1) % n);
        float ux = p[0] - a[0], uy = p[1] - a[1], vx = c[0] - p[0], vy = c[1] - p[1];
        float ul = root(ux * ux + uy * uy), vl = root(vx * vx + vy * vy), nx, ny, mx, my, k;
        ux /= ul; uy /= ul; vx /= vl; vy /= vl;
        nx = uy; ny = -ux; mx = vy; my = -vx;
        k = side * r / (1 + nx * mx + ny * my);
        to[2 * i] = bits(p[0] + (nx + mx) * k); to[2 * i + 1] = bits(p[1] + (ny + my) * k);
    }
}
static void draw(DWORD *px, int how, float width, int shape, int smooth, int report) {
    GPOBJ image = 0, g = 0, pen = 0, brush = 0, path = 0; int i, n = (int)SHAPES[shape][0]; float r = width / 2;
    static DWORD pts[24], outer[24], inner[24];
    for (i = 0; i < 2 * n; i++) pts[i] = bits(SHAPES[shape][1 + i]);
    for (i = 0; i < 48 * 40; i++) px[i] = 0;
    GdipCreateBitmapFromScan0(48, 40, 192, 0x26200a, px, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetSmoothingMode(g, smooth);
    GdipCreatePen1(0xff000000u, bits(width), 2, &pen);
    GdipCreateSolidFill(0xff000000u, &brush);
    GdipCreatePath(0, &path);
    if (how == 0) GdipDrawPolygon(g, pen, pts, n);
    else if (how == 1) {
        miter(SHAPES[shape] + 1, n, r, 1, outer);
        miter(SHAPES[shape] + 1, n, r, -1, inner);
        GdipAddPathPolygon(path, outer, n);
        GdipAddPathPolygon(path, inner, n);
        GdipFillPath(g, brush, path);
    } else {
        GdipAddPathPolygon(path, pts, n);
        GdipWidenPath(path, pen, 0, bits(0.25f));
        if (report) {
            static DWORD out_pts[96]; static unsigned char types[48]; int m = 0;
            GdipGetPointCount(path, &m);
            if (m > 48) m = 48;
            GdipGetPathPoints(path, out_pts, m); GdipGetPathTypes(path, types, m);
            for (i = 0; i < m; i++) { say_hex(out_pts[2 * i]); say(","); say_hex(out_pts[2 * i + 1]); say(":"); say_hex(types[i]); say(" "); }
            end_line();
        }
        GdipFillPath(g, brush, path);
    }
    GdipDeletePath(path); GdipDeletePen(pen);
    GdipDeleteGraphics(g); GdipDisposeImage(image);
}
static const float WIDTHS[5] = {2, 3, 4, 5, 8};
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int w, r, i, s;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (s = 0; s < 2; s++) for (w = 0; w < 5; w++) {
        say_dec((DWORD)s); say(" "); say_dec((DWORD)w);
        for (r = 0; r < 6; r++) {
            int diff = 0, diff2 = 0, on = 0;
            draw(a, 0, WIDTHS[w], r, s * 4, 0);
            draw(b, 1, WIDTHS[w], r, s * 4, 0);
            for (i = 0; i < 48 * 40; i++) { diff += a[i] != b[i]; on += a[i] != 0; }
            draw(b, 2, WIDTHS[w], r, s * 4, 0);
            for (i = 0; i < 48 * 40; i++) diff2 += a[i] != b[i];
            say(" "); say_dec((DWORD)diff); say("|"); say_dec((DWORD)diff2); say("/"); say_dec((DWORD)on);
        }
        end_line();
    }
    for (r = 0; r < 6; r++) draw(b, 2, 4, r, 0, 1);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
