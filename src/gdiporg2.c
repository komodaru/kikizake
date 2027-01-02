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
void entry(void) {
    DWORD token = gp_start(), info[11], state;
    void *bits, *bitmap, *dc;
    int i, k, draw, rect[4], pts[4], yes, ox, oy;
    DWORD el[6];
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 11; i++) info[i] = 0;
    info[0] = 40; info[1] = 32; info[2] = (DWORD)-24; info[3] = 1 | 32 << 16;
    for (draw = 0; draw < 3; draw++) for (k = 0; k < 3; k++) {
        GPOBJ g = 0, brush = 0, m = 0;
        int a[2] = {0, 0}, b[2] = {8, 0};
        dc = CreateCompatibleDC(0);
        bitmap = CreateDIBSection(0, info, 0, &bits, 0, 0);
        SelectObject(dc, bitmap);
        for (i = 0; i < 32 * 24; i++) ((DWORD *)bits)[i] = 0x00202020;
        if (k == 1) SetViewportOrgEx(dc, 5, 3, 0);
        if (k == 2) SetViewportOrgEx(dc, 5, 3, 0);
        GdipCreateFromHDC(dc, &g);
        if (k == 2) SetViewportOrgEx(dc, 0, 0, 0);
        if (k == 0) GdipTranslateWorldTransform(g, 0x40a00000, 0x40400000, 0);
        if (draw == 0) GdipCreateHatchBrush(3, 0xffff0000u, 0xff00ff00u, &brush);
        else if (draw == 1) GdipCreateLineBrushI(a, b, 0xff000000u, 0xffffffffu, 0, &brush);
        else GdipCreateSolidFill(0xff408040, &brush);
        if (draw == 2) { GdipBeginContainer2(g, &state); GdipSetClipRectI(g, 1, 1, 7, 5, 0); }
        GdipFillRectangleI(g, brush, 0, 0, 16, 12);
        say("case "); say_dec((DWORD)draw); say(" "); say_dec((DWORD)k); end_line();
        GdipGetVisibleClipBoundsI(g, rect); ints("visible", rect, 4);
        GdipGetClipBoundsI(g, rect); ints("clip", rect, 4);
        pts[0] = 1; pts[1] = 1; pts[2] = 0; pts[3] = 0;
        GdipTransformPointsI(g, 2, 0, pts, 2); ints("device", pts, 4);
        pts[0] = 1; pts[1] = 1; pts[2] = 0; pts[3] = 0;
        GdipTransformPointsI(g, 1, 0, pts, 2); ints("page", pts, 4);
        GdipIsVisiblePointI(g, 29, 22, &yes); ints("seen", &yes, 1);
        GdipIsVisiblePointI(g, -2, -1, &yes); ints("seen", &yes, 1);
        GdipGetRenderingOrigin(g, &ox, &oy); rect[0] = ox; rect[1] = oy; ints("origin", rect, 2);
        GdipCreateMatrix(&m); GdipGetWorldTransform(g, m); GdipGetMatrixElements(m, el);
        GdipResetWorldTransform(g);
        GdipGetVisibleClipBoundsI(g, rect); ints("reset", rect, 4);
        say("world"); for (i = 0; i < 6; i++) { say(" "); say_hex(el[i]); } end_line();
        if (draw == 2) GdipEndContainer(g, state);
        GdipDeleteGraphics(g);
        picture((DWORD *)bits);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
