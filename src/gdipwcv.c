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
IMPORT DWORD WINAPI GdipAddPathEllipse(GPOBJ path, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipAddPathBezier(GPOBJ path, REAL a, REAL b, REAL c, REAL d, REAL e, REAL f, REAL g, REAL h);
IMPORT DWORD WINAPI GdipFlattenPath(GPOBJ path, GPOBJ matrix, REAL flatness);
IMPORT DWORD WINAPI GdipAddPathLine2(GPOBJ path, const REAL *pts, int n);
IMPORT DWORD WINAPI GdipWidenPath(GPOBJ path, GPOBJ pen, GPOBJ matrix, REAL flatness);
IMPORT DWORD WINAPI GdipSetPathFillMode(GPOBJ path, int mode);
IMPORT DWORD WINAPI GdipGetPointCount(GPOBJ path, int *n);
IMPORT DWORD WINAPI GdipGetPathPoints(GPOBJ path, REAL *pts, int n);
IMPORT DWORD WINAPI GdipGetPathTypes(GPOBJ path, unsigned char *types, int n);
static DWORD out_pts[800];
static unsigned char types[400];
static void dump(GPOBJ path) {
    int m = 0, i;
    GdipGetPointCount(path, &m);
    say_dec((DWORD)m); say(" ");
    if (m > 400) m = 400;
    GdipGetPathPoints(path, out_pts, m); GdipGetPathTypes(path, types, m);
    for (i = 0; i < m; i++) { say_hex(out_pts[2 * i]); say(","); say_hex(out_pts[2 * i + 1]); say(":"); say_hex(types[i]); say(" "); }
    end_line();
}
static void shape(GPOBJ path, int r) {
    if (r == 0) GdipAddPathEllipse(path, bits(5), bits(5), bits(30), bits(20));
    else if (r == 1) GdipAddPathEllipse(path, bits(5), bits(5), bits(8), bits(8));
    else if (r == 2) GdipAddPathBezier(path, bits(5), bits(25), bits(10), bits(2), bits(30), bits(40), bits(38), bits(8));
    else GdipAddPathEllipse(path, bits(3.5f), bits(4.25f), bits(21.5f), bits(33));
}
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int r, w;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (r = 0; r < 4; r++) for (w = 0; w < 2; w++) {
        GPOBJ pen = 0, path = 0;
        GdipCreatePen1(0xff000000u, bits(w ? 5 : 2), 2, &pen);
        GdipCreatePath(0, &path); shape(path, r); GdipFlattenPath(path, 0, bits(0.25f)); dump(path); GdipDeletePath(path);
        GdipCreatePath(0, &path); shape(path, r); GdipWidenPath(path, pen, 0, bits(0.25f)); dump(path); GdipDeletePath(path);
        GdipDeletePen(pen);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
