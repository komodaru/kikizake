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
static const float SHAPES[12][14] = {{1, 3, 12, 30, 35, 8, 5, 5}, {1, 5, 5, 5, 20, 5, 35, 5, 35, 30, 5, 30}, {1, 3, 5, 20, 40, 17, 40, 23}, {1, 3, 5, 20, 40, 19, 40, 21}, {1, 4, 5, 5, 30, 5, 30, 5, 30, 30}, {1, 4, 5, 5, 30, 30, 30, 5, 5, 30}, {0, 3, 5, 5, 35, 8, 12, 30}, {0, 3, 12, 30, 35, 8, 5, 5}, {0, 6, 5, 5, 22, 5, 22, 18, 36, 18, 36, 32, 5, 32}, {0, 3, 5, 20, 40, 19, 5, 18}, {0, 3, 5, 5, 20, 5, 35, 5}, {0, 2, 5, 5, 35, 8}};
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int r, i;
    static DWORD pts[16], out_pts[96];
    static unsigned char types[48];
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (r = 0; r < 12; r++) {
        GPOBJ pen = 0, path = 0; int n = (int)SHAPES[r][1], closed = (int)SHAPES[r][0], m = 0;
        for (i = 0; i < 2 * n; i++) pts[i] = bits(SHAPES[r][2 + i]);
        GdipCreatePen1(0xff000000u, bits(4), 2, &pen);
        GdipCreatePath(0, &path);
        if (closed) GdipAddPathPolygon(path, pts, n); else GdipAddPathLine2(path, pts, n);
        GdipWidenPath(path, pen, 0, bits(0.25f));
        GdipGetPointCount(path, &m);
        if (m > 48) m = 48;
        GdipGetPathPoints(path, out_pts, m); GdipGetPathTypes(path, types, m);
        say_dec((DWORD)r); say(" ");
        for (i = 0; i < m; i++) { say_hex(out_pts[2 * i]); say(","); say_hex(out_pts[2 * i + 1]); say(":"); say_hex(types[i]); say(" "); }
        end_line();
        GdipDeletePath(path); GdipDeletePen(pen);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
