/* ビューポートと窓の原点をずらした DC への GDI+ の描画の画素を書く。 */
#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateFromHDC(void *dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT void *WINAPI CreateCompatibleDC(void *dc);
IMPORT void *WINAPI CreateDIBSection(void *dc, const void *info, DWORD usage, void **bits, void *section, DWORD offset);
IMPORT void *WINAPI SelectObject(void *dc, void *object);
IMPORT int WINAPI SetViewportOrgEx(void *dc, int x, int y, void *old);
IMPORT int WINAPI SetWindowOrgEx(void *dc, int x, int y, void *old);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int a, int b, int c, int d);
IMPORT DWORD WINAPI GdipGetVisibleClipBoundsI(GPOBJ g, int *rect);
IMPORT DWORD WINAPI GdipCreateHatchBrush(int style, DWORD fore, DWORD back, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateLineBrushI(const int *a, const int *b, DWORD c1, DWORD c2, int wrap, GPOBJ *made);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL dx, REAL dy, int order);
IMPORT DWORD WINAPI GdipTransformPointsI(GPOBJ g, int dest, int src, int *points, int count);
IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int mode);
IMPORT DWORD WINAPI GdipGetClipBoundsI(GPOBJ g, int *rect);
IMPORT DWORD WINAPI GdipIsVisiblePointI(GPOBJ g, int x, int y, int *result);
IMPORT DWORD WINAPI GdipBeginContainer2(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipEndContainer(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
IMPORT DWORD WINAPI GdipGetWorldTransform(GPOBJ g, GPOBJ matrix);
IMPORT DWORD WINAPI GdipCreateMatrix(GPOBJ *made);
IMPORT DWORD WINAPI GdipGetMatrixElements(GPOBJ matrix, DWORD *out);
IMPORT DWORD WINAPI GdipSetRenderingOrigin(GPOBJ g, int x, int y);
IMPORT DWORD WINAPI GdipGetRenderingOrigin(GPOBJ g, int *x, int *y);
IMPORT int WINAPI SetMapMode(void *dc, int mode);
IMPORT int WINAPI SetWindowExtEx(void *dc, int x, int y, void *old);
IMPORT int WINAPI SetViewportExtEx(void *dc, int x, int y, void *old);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL sx, REAL sy, int order);
static DWORD hash;
static void picture(DWORD *px) {
    static const char digits[] = "0123456789abcdef";
    int x, y; char line[33];
    for (y = 0; y < 24; y++) {
        for (x = 0; x < 32; x++) { DWORD p = px[y * 32 + x] & 0xffffff; line[x] = digits[(p >> 20 & 12) | (p >> 14 & 2) | (p >> 7 & 1)]; }
        line[32] = 0; say(line); end_line();
    }
}
static void ints(const char *name, int *v, int n) { int i; say(name); for (i = 0; i < n; i++) { say(" "); say_dec((DWORD)v[i]); } end_line(); }
static void *surface(void **bits, DWORD *info) {
    int i; void *dc = CreateCompatibleDC(0), *bitmap = CreateDIBSection(0, info, 0, bits, 0, 0);
    SelectObject(dc, bitmap);
    for (i = 0; i < 32 * 24; i++) ((DWORD *)*bits)[i] = 0x00202020;
    return dc;
}
static void report(GPOBJ g) {
    int rect[4], ox, oy;
    GdipGetVisibleClipBoundsI(g, rect); ints("visible", rect, 4);
    GdipGetRenderingOrigin(g, &ox, &oy); rect[0] = ox; rect[1] = oy; ints("origin", rect, 2);
}
void entry(void) {
    DWORD token = gp_start(), info[11];
    void *bits, *dc;
    int i, k;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 11; i++) info[i] = 0;
    info[0] = 40; info[1] = 32; info[2] = (DWORD)-24; info[3] = 1 | 32 << 16;
    for (k = 0; k < 11; k++) {
        GPOBJ g = 0, brush = 0, pen = 0;
        dc = surface(&bits, info);
        if (k >= 1 && k <= 4) SetViewportOrgEx(dc, 5, 3, 0);
        if (k == 5) { SetViewportOrgEx(dc, 7, 1, 0); SetWindowOrgEx(dc, 2, -3, 0); }
        if (k == 6) { SetViewportOrgEx(dc, 5, 3, 0); }
        if (k == 7) { SetMapMode(dc, 8); SetWindowExtEx(dc, 1, 1, 0); SetViewportExtEx(dc, 2, 2, 0); }
        if (k == 9) { SetMapMode(dc, 8); }
        if (k == 10) { SetMapMode(dc, 8); SetWindowExtEx(dc, 1, 1, 0); SetViewportExtEx(dc, 2, 2, 0); SetViewportOrgEx(dc, 5, 3, 0); }
        GdipCreateFromHDC(dc, &g);
        if (k == 8) { SetMapMode(dc, 8); SetWindowExtEx(dc, 1, 1, 0); SetViewportExtEx(dc, 2, 2, 0); }
        say("case "); say_dec((DWORD)k); end_line();
        report(g);
        if (k == 2) GdipSetRenderingOrigin(g, 0, 0);
        if (k == 3) GdipSetRenderingOrigin(g, 2, 1);
        if (k == 4) GdipSetRenderingOrigin(g, 5, 3);
        if (k == 0) GdipSetRenderingOrigin(g, 0, 0);
        if (k == 6) GdipScaleWorldTransform(g, 0x40000000, 0x40000000, 0);
        GdipCreateHatchBrush(3, 0xffff0000u, 0xff00ff00u, &brush);
        GdipFillRectangleI(g, brush, 1, 1, 12, 9);
        GdipCreatePen1(0xffffffffu, 0x3f800000, 2, &pen);
        GdipDrawLineI(g, pen, 0, 11, 14, 14);
        report(g);
        GdipDeleteGraphics(g);
        picture((DWORD *)bits);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
