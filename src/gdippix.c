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
void entry(void) {
    DWORD token = gp_start();
    static const DWORD M[6] = {0x3f5db3d7, 0x3f000000, 0xbf000000, 0x3f5db3d7, 0x41400000, 0x3f800000};
    GPOBJ pen = 0, matrix = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreatePen1(0xffffffff, 0x3f800000, 0, &pen);
    GdipCreateMatrix2(M[0], M[1], M[2], M[3], M[4], M[5], &matrix);
    GdipSetWorldTransform(g, matrix);
    GdipSetSmoothingMode(g, 4);
    dump(1, GdipDrawArc(g, pen, RS[5][0], RS[5][1], RS[5][2], RS[5][3], ANGLES[5][0], ANGLES[5][1]));
    {
        GPOBJ path = 0; int n = 0, i; static DWORD pts[64];
        GdipCreatePath(0, &path);
        GdipAddPathArc(path, RS[5][0], RS[5][1], RS[5][2], RS[5][3], ANGLES[5][0], ANGLES[5][1]);
        GdipGetPointCount(path, &n);
        GdipGetPathPoints(path, pts, n);
        say("q"); for (i = 0; i < n * 2; i++) { say(" "); say_hex(pts[i]); } end_line(); gp_flush();
        dump(3, GdipDrawPath(g, pen, path));
    }
    dump(4, GdipDrawBezier(g, pen, 0x40b00000, 0x41540000, 0x40b00000, 0x418367b4, 0x40d59bab, 0x41980000, 0x41020000, 0x41980000));
    dump(2, GdipDrawPie(g, pen, RS[5][0], RS[5][1], RS[5][2], RS[5][3], ANGLES[5][0], ANGLES[5][1]));
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
