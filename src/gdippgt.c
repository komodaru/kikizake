/*
 * 道のグラデーションの筆で長方形を塗った画素を出す。
 */
#include "gdiplus.h"
#include "gdipfam.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipCreatePathGradientI(const int *points, int count, int wrap, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetPathGradientCenterColor(GPOBJ brush, DWORD color);
IMPORT DWORD WINAPI GdipSetPathGradientSurroundColorsWithCount(GPOBJ brush, const DWORD *colors, int *count);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipCreatePathGradient(const DWORD *points, int count, int wrap, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetPathGradientCenterPoint(GPOBJ brush, const DWORD *point);
IMPORT DWORD WINAPI GdipFillEllipseI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ brush);
static DWORD canvas[64 * 64];
typedef struct { int n; DWORD points[12]; DWORD center, around; int moved; DWORD at[2]; int rect[4]; int ellipse, smoothing; DWORD under; } Case;
static const Case CASES[30] = {
    {4, {0x41d80000, 0x42580000, 0x41300000, 0x422c0000, 0x41a00000, 0x42180000, 0x42340000, 0x41400000}, 0xff870d67, 0xff3c6e30, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 0, 0x0},
    {4, {0x41d80000, 0x42580000, 0x41300000, 0x422c0000, 0x41a00000, 0x42180000, 0x42340000, 0x41400000}, 0xff870d67, 0xff3c6e30, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x0},
    {4, {0x41d80000, 0x42580000, 0x41300000, 0x422c0000, 0x41a00000, 0x42180000, 0x42340000, 0x41400000}, 0xff870d67, 0xff3c6e30, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 4, 0xff336699},
    {4, {0x41d80000, 0x42580000, 0x41300000, 0x422c0000, 0x41a00000, 0x42180000, 0x42340000, 0x41400000}, 0xff870d67, 0xff3c6e30, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x80336699},
    {4, {0x41d80000, 0x42580000, 0x41300000, 0x422c0000, 0x41a00000, 0x42180000, 0x42340000, 0x41400000}, 0xff870d67, 0xff3c6e30, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 0, 0xff336699},
    {6, {0x42416c5e, 0x42164165, 0x41fad8b1, 0x423e3c0d, 0x41d0167d, 0x425ed7f2, 0x40473b5c, 0x420cb897, 0x420547fe, 0x41bcbbf1, 0x423582ca, 0x4124cb7c}, 0xff6d13be, 0xff7c0579, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 0, 0x0},
    {6, {0x42416c5e, 0x42164165, 0x41fad8b1, 0x423e3c0d, 0x41d0167d, 0x425ed7f2, 0x40473b5c, 0x420cb897, 0x420547fe, 0x41bcbbf1, 0x423582ca, 0x4124cb7c}, 0xff6d13be, 0xff7c0579, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x0},
    {6, {0x42416c5e, 0x42164165, 0x41fad8b1, 0x423e3c0d, 0x41d0167d, 0x425ed7f2, 0x40473b5c, 0x420cb897, 0x420547fe, 0x41bcbbf1, 0x423582ca, 0x4124cb7c}, 0xff6d13be, 0xff7c0579, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 4, 0xff336699},
    {6, {0x42416c5e, 0x42164165, 0x41fad8b1, 0x423e3c0d, 0x41d0167d, 0x425ed7f2, 0x40473b5c, 0x420cb897, 0x420547fe, 0x41bcbbf1, 0x423582ca, 0x4124cb7c}, 0xff6d13be, 0xff7c0579, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x80336699},
    {6, {0x42416c5e, 0x42164165, 0x41fad8b1, 0x423e3c0d, 0x41d0167d, 0x425ed7f2, 0x40473b5c, 0x420cb897, 0x420547fe, 0x41bcbbf1, 0x423582ca, 0x4124cb7c}, 0xff6d13be, 0xff7c0579, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 0, 0xff336699},
    {4, {0x41880000, 0x42180000, 0x40400000, 0x42140000, 0x41b00000, 0x41b80000, 0x426c0000, 0x41a80000}, 0x8b627766, 0x60195557, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 0, 0x0},
    {4, {0x41880000, 0x42180000, 0x40400000, 0x42140000, 0x41b00000, 0x41b80000, 0x426c0000, 0x41a80000}, 0x8b627766, 0x60195557, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x0},
    {4, {0x41880000, 0x42180000, 0x40400000, 0x42140000, 0x41b00000, 0x41b80000, 0x426c0000, 0x41a80000}, 0x8b627766, 0x60195557, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 4, 0xff336699},
    {4, {0x41880000, 0x42180000, 0x40400000, 0x42140000, 0x41b00000, 0x41b80000, 0x426c0000, 0x41a80000}, 0x8b627766, 0x60195557, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x80336699},
    {4, {0x41880000, 0x42180000, 0x40400000, 0x42140000, 0x41b00000, 0x41b80000, 0x426c0000, 0x41a80000}, 0x8b627766, 0x60195557, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 0, 0xff336699},
    {6, {0x424c0000, 0x42040000, 0x41700000, 0x42580000, 0x41a80000, 0x41b80000, 0x41b00000, 0x41b80000, 0x42180000, 0x40e00000, 0x42580000, 0x41b00000}, 0xd3e1b677, 0x7334f2d5, 1, {0x42100000, 0x42140000}, {0, 0, 64, 64}, 1, 0, 0x0},
    {6, {0x424c0000, 0x42040000, 0x41700000, 0x42580000, 0x41a80000, 0x41b80000, 0x41b00000, 0x41b80000, 0x42180000, 0x40e00000, 0x42580000, 0x41b00000}, 0xd3e1b677, 0x7334f2d5, 1, {0x42100000, 0x42140000}, {0, 0, 64, 64}, 1, 4, 0x0},
    {6, {0x424c0000, 0x42040000, 0x41700000, 0x42580000, 0x41a80000, 0x41b80000, 0x41b00000, 0x41b80000, 0x42180000, 0x40e00000, 0x42580000, 0x41b00000}, 0xd3e1b677, 0x7334f2d5, 1, {0x42100000, 0x42140000}, {0, 0, 64, 64}, 0, 4, 0xff336699},
    {6, {0x424c0000, 0x42040000, 0x41700000, 0x42580000, 0x41a80000, 0x41b80000, 0x41b00000, 0x41b80000, 0x42180000, 0x40e00000, 0x42580000, 0x41b00000}, 0xd3e1b677, 0x7334f2d5, 1, {0x42100000, 0x42140000}, {0, 0, 64, 64}, 1, 4, 0x80336699},
    {6, {0x424c0000, 0x42040000, 0x41700000, 0x42580000, 0x41a80000, 0x41b80000, 0x41b00000, 0x41b80000, 0x42180000, 0x40e00000, 0x42580000, 0x41b00000}, 0xd3e1b677, 0x7334f2d5, 1, {0x42100000, 0x42140000}, {0, 0, 64, 64}, 0, 0, 0xff336699},
    {3, {0x42188a9c, 0x4217f075, 0x41b097a7, 0x418bc40b, 0x422fe518, 0x41a80d71}, 0x495da06b, 0xcd58ac2d, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 0, 0x0},
    {3, {0x42188a9c, 0x4217f075, 0x41b097a7, 0x418bc40b, 0x422fe518, 0x41a80d71}, 0x495da06b, 0xcd58ac2d, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x0},
    {3, {0x42188a9c, 0x4217f075, 0x41b097a7, 0x418bc40b, 0x422fe518, 0x41a80d71}, 0x495da06b, 0xcd58ac2d, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 4, 0xff336699},
    {3, {0x42188a9c, 0x4217f075, 0x41b097a7, 0x418bc40b, 0x422fe518, 0x41a80d71}, 0x495da06b, 0xcd58ac2d, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x80336699},
    {3, {0x42188a9c, 0x4217f075, 0x41b097a7, 0x418bc40b, 0x422fe518, 0x41a80d71}, 0x495da06b, 0xcd58ac2d, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 0, 0xff336699},
    {3, {0x4225d34a, 0x42481505, 0x41496cbe, 0x41b3e03e, 0x420dcbb3, 0x41b3d206}, 0xa740b54f, 0xca377368, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 0, 0x0},
    {3, {0x4225d34a, 0x42481505, 0x41496cbe, 0x41b3e03e, 0x420dcbb3, 0x41b3d206}, 0xa740b54f, 0xca377368, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x0},
    {3, {0x4225d34a, 0x42481505, 0x41496cbe, 0x41b3e03e, 0x420dcbb3, 0x41b3d206}, 0xa740b54f, 0xca377368, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 4, 0xff336699},
    {3, {0x4225d34a, 0x42481505, 0x41496cbe, 0x41b3e03e, 0x420dcbb3, 0x41b3d206}, 0xa740b54f, 0xca377368, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 1, 4, 0x80336699},
    {3, {0x4225d34a, 0x42481505, 0x41496cbe, 0x41b3e03e, 0x420dcbb3, 0x41b3d206}, 0xa740b54f, 0xca377368, 0, {0x00000000, 0x00000000}, {0, 0, 64, 64}, 0, 0, 0xff336699},
};
void entry(void) {
    DWORD token; int k, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (k = 0; k < 30; k++) {
        const Case *c = &CASES[k];
        GPOBJ image = 0, g = 0, brush = 0;
        DWORD status; int n = 1;
        for (i = 0; i < 64 * 64; i++) canvas[i] = c->under;
        GdipCreateBitmapFromScan0(64, 64, 256, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetSmoothingMode(g, c->smoothing);
        GdipCreatePathGradient(c->points, c->n, 4, &brush);
        GdipSetPathGradientCenterColor(brush, c->center);
        GdipSetPathGradientSurroundColorsWithCount(brush, &c->around, &n);
        if (c->moved) GdipSetPathGradientCenterPoint(brush, c->at);
        status = c->ellipse ? GdipFillEllipseI(g, brush, 4, 6, 50, 44) : GdipFillRectangleI(g, brush, c->rect[0], c->rect[1], c->rect[2], c->rect[3]);
        GdipDeleteBrush(brush);
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        say("r "); say_hex((DWORD)k); say(" "); say_status(status); end_line();
        for (i = 0; i < 64 * 64; i++) if (canvas[i]) { say("p "); say_hex((DWORD)i); say(" "); say_hex(canvas[i]); end_line(); }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
