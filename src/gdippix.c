#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int unit);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ g, REAL scale);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
static DWORD pixels[1024];
static GPOBJ g, image;
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD c, GPOBJ *b);
IMPORT DWORD WINAPI GdipFillPolygon(GPOBJ g, GPOBJ b, const void *p, int n, int mode);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ b);
static void dump(DWORD id, DWORD st) {
    int i;
    say("d "); say_hex(id); say(" "); say_hex(st);
    for (i = 0; i < 1024; i++) if (pixels[i] >> 24) { say(" "); say_hex((DWORD)i << 16 | pixels[i] >> 24); }
    end_line(); gp_flush();
    for (i = 0; i < 1024; i++) pixels[i] = 0;
}
__attribute__((unused)) static void row(DWORD id, DWORD st) {
    DWORD sum = 2166136261u;
    int i, x, y;
    say("r "); say_hex(id); say(" "); say_hex(st);
    for (i = 0; i < 1024; i++) sum = (sum ^ pixels[i]) * 16777619u;
    say(" "); say_hex(sum);
    for (y = 0; y < 32; y++) { DWORD bits = 0; for (x = 0; x < 32; x++) if (pixels[y * 32 + x] >> 24) bits |= 1u << x; say(" "); say_hex(bits); }
    end_line();
    for (i = 0; i < 1024; i++) pixels[i] = 0;
}
IMPORT DWORD WINAPI GdipFillRectangles(GPOBJ g, GPOBJ b, const DWORD *r, int n);
IMPORT DWORD WINAPI GdipDrawEllipse(GPOBJ g, GPOBJ p, DWORD x, DWORD y, DWORD w, DWORD h);
IMPORT DWORD WINAPI GdipDrawBezier(GPOBJ g, GPOBJ p, DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f, DWORD g2, DWORD h);
IMPORT DWORD WINAPI GdipDrawPath(GPOBJ g, GPOBJ p, GPOBJ path);
IMPORT DWORD WINAPI GdipCreatePath(int fill, GPOBJ *path);
IMPORT DWORD WINAPI GdipCreatePath2(const DWORD *pts, const PIXEL_BYTE *types, int count, int fill, GPOBJ *path);
IMPORT DWORD WINAPI GdipAddPathEllipse(GPOBJ path, DWORD x, DWORD y, DWORD w, DWORD h);
IMPORT DWORD WINAPI GdipAddPathRectangle(GPOBJ path, DWORD x, DWORD y, DWORD w, DWORD h);
IMPORT DWORD WINAPI GdipDeletePath(GPOBJ path);
IMPORT DWORD WINAPI GdipCreateMatrix2(DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f, GPOBJ *m);
static const DWORD RS[16][8] = {{0x40c00000, 0x40500000, 0x41140000, 0x41540000, 0x3fe00000, 0x40000000, 0x41800000, 0x41380000},
{0x40200000, 0x40d80000, 0x41440000, 0x40700000, 0x41100000, 0x40880000, 0x40600000, 0x40880000},
{0x40f80000, 0x40f00000, 0x40800000, 0x40d80000, 0x40100000, 0x411c0000, 0x411c0000, 0x40700000},
{0x41200000, 0x40300000, 0x40d00000, 0x41500000, 0x41300000, 0x41240000, 0x40700000, 0x41400000},
{0x41240000, 0x40e80000, 0x40700000, 0x40d00000, 0x3fc00000, 0x411c0000, 0x41840000, 0x40a00000},
{0x40b00000, 0x40f00000, 0x40a80000, 0x41380000, 0x40300000, 0x41200000, 0x40f80000, 0x413c0000},
{0x413c0000, 0x40700000, 0x40900000, 0x41440000, 0x41200000, 0x41300000, 0x40c00000, 0x410c0000},
{0x40200000, 0x411c0000, 0x41640000, 0x40800000, 0x41200000, 0x3fe00000, 0x414c0000, 0x40c80000},
{0x410c0000, 0x413c0000, 0x41380000, 0x411c0000, 0x41540000, 0x40c00000, 0x41240000, 0x41440000},
{0x41040000, 0x40d80000, 0x40f80000, 0x40d80000, 0x41580000, 0x40700000, 0x41600000, 0x41740000},
{0x40980000, 0x40100000, 0x41400000, 0x40f80000, 0x41140000, 0x410c0000, 0x41880000, 0x41040000},
{0x41480000, 0x41000000, 0x40f00000, 0x41480000, 0x40000000, 0x40300000, 0x41300000, 0x41180000},
{0x40600000, 0x41500000, 0x41040000, 0x40a80000, 0x410c0000, 0x40f00000, 0x40600000, 0x41580000},
{0x40000000, 0x41500000, 0x413c0000, 0x41400000, 0x41580000, 0x40c00000, 0x41040000, 0x41600000},
{0x40d00000, 0x41280000, 0x412c0000, 0x41440000, 0x415c0000, 0x41040000, 0x40800000, 0x41820000},
{0x40100000, 0x40a80000, 0x41280000, 0x41600000, 0x41380000, 0x40000000, 0x40700000, 0x41680000}};
static const DWORD ANGLES[16][2] = {{0x00000000, 0x43340000}, {0x42340000, 0x43070000}, {0x42b40000, 0xc3340000}, {0xc2340000, 0x43870000},
{0x43070000, 0x42200000}, {0x43340000, 0xc2b40000}, {0x41f00000, 0x43a5c000}, {0x42f70000, 0x43b3c000},
{0x43960000, 0xc3960000}, {0x40000000, 0x43b40000}, {0x42b40000, 0xc3d20000}, {0x43820000, 0x42b40000},
{0x00000000, 0x00000000}, {0x43480000, 0x41200000}, {0xc3070000, 0xc2200000}, {0x42c80000, 0x43000000}};
IMPORT DWORD WINAPI GdipGetPointCount(GPOBJ path, int *n);
IMPORT DWORD WINAPI GdipGetPathPoints(GPOBJ path, DWORD *pts, int n);
IMPORT DWORD WINAPI GdipAddPathArc(GPOBJ path, DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f);
IMPORT DWORD WINAPI GdipDrawArc(GPOBJ g, GPOBJ p, DWORD x, DWORD y, DWORD w, DWORD h, DWORD a, DWORD b);
IMPORT DWORD WINAPI GdipDrawArcI(GPOBJ g, GPOBJ p, int x, int y, int w, int h, DWORD a, DWORD b);
IMPORT DWORD WINAPI GdipDrawPie(GPOBJ g, GPOBJ p, DWORD x, DWORD y, DWORD w, DWORD h, DWORD a, DWORD b);
IMPORT DWORD WINAPI GdipDrawPieI(GPOBJ g, GPOBJ p, int x, int y, int w, int h, DWORD a, DWORD b);
IMPORT DWORD WINAPI GdipFillPie(GPOBJ g, GPOBJ br, DWORD x, DWORD y, DWORD w, DWORD h, DWORD a, DWORD b);
IMPORT DWORD WINAPI GdipFillPieI(GPOBJ g, GPOBJ br, int x, int y, int w, int h, DWORD a, DWORD b);
IMPORT DWORD WINAPI GdipCreatePath2(const DWORD *pts, const PIXEL_BYTE *types, int count, int fill, GPOBJ *path);
void entry(void) {
    DWORD token = gp_start();
    GPOBJ pen = 0, path = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreatePen1(0xffffffff, 0x3f800000, 0, &pen);
    { static const DWORD P0[] = {0x40533333,0x40833333,0x416b3333,0x41bccccd}; static const PIXEL_BYTE T0[] = {0,1};
      GdipCreatePath2(P0, T0, 2, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x0, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x1, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    { static const DWORD P1[] = {0x40533333,0x40833333,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd}; static const PIXEL_BYTE T1[] = {0,1,1};
      GdipCreatePath2(P1, T1, 3, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x10, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x11, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    { static const DWORD P2[] = {0x40533333,0x40833333,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd}; static const PIXEL_BYTE T2[] = {0,1,3,3,3};
      GdipCreatePath2(P2, T2, 5, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x20, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x21, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    { static const DWORD P3[] = {0x40533333,0x40833333,0x416b3333,0x41bccccd,0x41d80000,0x41166666}; static const PIXEL_BYTE T3[] = {0,1,1};
      GdipCreatePath2(P3, T3, 3, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x30, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x31, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    { static const DWORD P4[] = {0x40533333,0x40833333,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd,0x41d80000,0x41166666}; static const PIXEL_BYTE T4[] = {0,1,1,1};
      GdipCreatePath2(P4, T4, 4, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x40, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x41, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    { static const DWORD P5[] = {0x40533333,0x40833333,0x40533333,0x40833333,0x416b3333,0x41bccccd}; static const PIXEL_BYTE T5[] = {0,1,1};
      GdipCreatePath2(P5, T5, 3, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x50, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x51, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    { static const DWORD P6[] = {0x40533333,0x40833333,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd,0x416b3333,0x41bccccd,0x41d80000,0x41166666}; static const PIXEL_BYTE T6[] = {0,1,3,3,3,1};
      GdipCreatePath2(P6, T6, 6, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x60, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x61, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    { static const DWORD P7[] = {0x416b3333,0x41bccccd,0x40533333,0x40833333,0x40533333,0x40833333}; static const PIXEL_BYTE T7[] = {0,1,1};
      GdipCreatePath2(P7, T7, 3, 0, &path);
      GdipSetSmoothingMode(g, 3); dump(0x70, GdipDrawPath(g, pen, path));
      GdipSetSmoothingMode(g, 4); dump(0x71, GdipDrawPath(g, pen, path));
      GdipDeletePath(path); path = 0; }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
