/* ビューポートか窓の原点をずらした DC への GDI+ の描画の画素と、描く先が答える座標を書く。 */
#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateFromHDC(void *dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipFillEllipseI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipCreateHatchBrush(int style, DWORD fore, DWORD back, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateLineBrushI(const int *a, const int *b, DWORD c1, DWORD c2, int wrap, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int a, int b, int c, int d);
IMPORT DWORD WINAPI GdipDrawRectangleI(GPOBJ g, GPOBJ pen, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawImageI(GPOBJ g, GPOBJ image, int x, int y);
IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int mode);
IMPORT DWORD WINAPI GdipGetClipBounds(GPOBJ g, DWORD *rect);
IMPORT DWORD WINAPI GdipGetVisibleClipBounds(GPOBJ g, DWORD *rect);
IMPORT DWORD WINAPI GdipIsVisiblePointI(GPOBJ g, int x, int y, int *result);
IMPORT DWORD WINAPI GdipTransformPointsI(GPOBJ g, int dest, int src, int *points, int count);
IMPORT DWORD WINAPI GdipGetRenderingOrigin(GPOBJ g, int *x, int *y);
IMPORT DWORD WINAPI GdipSetRenderingOrigin(GPOBJ g, int x, int y);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipBeginContainer2(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipEndContainer(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipSaveGraphics(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipRestoreGraphics(GPOBJ g, DWORD state);
IMPORT void *WINAPI CreateCompatibleDC(void *dc);
IMPORT void *WINAPI CreateDIBSection(void *dc, const void *info, DWORD usage, void **bits, void *section, DWORD offset);
IMPORT void *WINAPI SelectObject(void *dc, void *object);
IMPORT int WINAPI SetViewportOrgEx(void *dc, int x, int y, void *old);
IMPORT int WINAPI SetWindowOrgEx(void *dc, int x, int y, void *old);

static void ints(const char *name, const int *v, int n) {
    int i;
    say(name);
    for (i = 0; i < n; i++) { say(" "); say_dec((DWORD)v[i]); }
    end_line();
}
static void hexes(const char *name, const DWORD *v) {
    int i;
    say(name);
    for (i = 0; i < 4; i++) { say(" "); say_hex(v[i]); }
    end_line();
}
static void picture(const DWORD *px) {
    static const char digits[] = "0123456789abcdef";
    char line[33];
    int x, y;
    for (y = 0; y < 24; y++) {
        for (x = 0; x < 32; x++) {
            DWORD p = px[y * 32 + x] & 0xffffff;
            line[x] = digits[(p >> 20 & 12) | (p >> 14 & 2) | (p >> 7 & 1)];
        }
        line[32] = 0;
        say(line); end_line();
    }
}
static void queries(GPOBJ g) {
    static const int spaces[4][2] = {{2, 0}, {1, 0}, {2, 1}, {1, 2}};
    DWORD bounds[4];
    int pts[4], yes, i, origin[2];
    GdipGetVisibleClipBounds(g, bounds); hexes("visible", bounds);
    GdipGetClipBounds(g, bounds); hexes("clip", bounds);
    for (i = 0; i < 4; i++) {
        pts[0] = 9; pts[1] = 7; pts[2] = 0; pts[3] = 0;
        GdipTransformPointsI(g, spaces[i][0], spaces[i][1], pts, 2); ints("points", pts, 4);
    }
    GdipIsVisiblePointI(g, 29, 22, &yes); ints("seen", &yes, 1);
    GdipIsVisiblePointI(g, -2, -1, &yes); ints("seen", &yes, 1);
    GdipGetRenderingOrigin(g, &origin[0], &origin[1]); ints("origin", origin, 2);
}
static DWORD dots[6 * 4];
static void draw(GPOBJ g, int what) {
    GPOBJ brush = 0, pen = 0, image = 0;
    int a[2] = {0, 0}, b[2] = {8, 0}, i;
    DWORD state = 0;
    if (what == 0) {
        GdipCreateSolidFill(0xff408040, &brush);
        GdipFillRectangleI(g, brush, 2, 2, 10, 6);
        GdipCreatePen1(0xffff8000u, 0x3f800000, 2, &pen);
        GdipDrawLineI(g, pen, 0, 12, 25, 20);
        GdipDrawRectangleI(g, pen, 14, 1, 9, 7);
    } else if (what == 1) {
        GdipCreateHatchBrush(3, 0xffff0000u, 0xff00ff00u, &brush);
        GdipFillRectangleI(g, brush, 0, 0, 16, 12);
        GdipSetRenderingOrigin(g, 2, 1);
        GdipFillRectangleI(g, brush, 10, 10, 12, 10);
    } else if (what == 2) {
        GdipCreateLineBrushI(a, b, 0xff000000u, 0xffffffffu, 0, &brush);
        GdipFillRectangleI(g, brush, 0, 0, 20, 10);
        GdipCreatePen1(0xffffffffu, 0x40800000, 2, &pen);
        GdipDrawLineI(g, pen, 2, 14, 24, 14);
    } else if (what == 3) {
        GdipCreateSolidFill(0xffffffffu, &brush);
        GdipSetSmoothingMode(g, 4);
        GdipFillEllipseI(g, brush, 1, 1, 17, 11);
    } else if (what == 4) {
        for (i = 0; i < 6 * 4; i++) dots[i] = 0xff000000u | (DWORD)i * 0x0a0805u;
        GdipCreateBitmapFromScan0(6, 4, 24, 0x26200a, dots, &image);
        GdipDrawImageI(g, image, 3, 2);
    } else {
        GdipCreateSolidFill(0xff00ffffu, &brush);
        GdipSaveGraphics(g, &state);
        GdipScaleWorldTransform(g, 0x40000000, 0x40000000, 0);
        GdipSetClipRectI(g, 1, 1, 6, 4, 0);
        queries(g);
        GdipFillRectangleI(g, brush, 0, 0, 20, 12);
        GdipRestoreGraphics(g, state);
        GdipBeginContainer2(g, &state);
        GdipFillRectangleI(g, brush, 14, 14, 3, 3);
        GdipResetWorldTransform(g);
        queries(g);
        GdipEndContainer(g, state);
    }
}
void entry(void) {
    DWORD token = gp_start(), info[11];
    void *bits, *bitmap, *dc;
    int i, shape, what;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 11; i++) info[i] = 0;
    info[0] = 40; info[1] = 32; info[2] = (DWORD)-24; info[3] = 1 | 32 << 16;
    for (shape = 0; shape < 4; shape++) for (what = 0; what < 6; what++) {
        GPOBJ g = 0;
        dc = CreateCompatibleDC(0);
        bitmap = CreateDIBSection(0, info, 0, &bits, 0, 0);
        SelectObject(dc, bitmap);
        for (i = 0; i < 32 * 24; i++) ((DWORD *)bits)[i] = 0x00202020;
        if (shape == 0) SetViewportOrgEx(dc, 5, 3, 0);
        if (shape == 1) SetWindowOrgEx(dc, 5, 3, 0);
        if (shape == 2) { SetViewportOrgEx(dc, 7, 1, 0); SetWindowOrgEx(dc, 2, -3, 0); }
        GdipCreateFromHDC(dc, &g);
        if (shape == 2) SetViewportOrgEx(dc, 0, 0, 0);
        if (shape == 3) SetViewportOrgEx(dc, 5, 3, 0);
        say("case "); say_dec((DWORD)shape); say(" "); say_dec((DWORD)what); end_line();
        queries(g);
        draw(g, what);
        GdipDeleteGraphics(g);
        picture((const DWORD *)bits);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
