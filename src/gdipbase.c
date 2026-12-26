/* GDI+ の入れ物の中で、外の変換と長さの単位がどう効くかを調べる。 */
#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipBeginContainer2(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipEndContainer(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipSaveGraphics(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipRestoreGraphics(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ g, REAL v);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipGetPageScale(GPOBJ g, REAL *v);
IMPORT DWORD WINAPI GdipGetPageUnit(GPOBJ g, int *v);
IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int mode);
IMPORT DWORD WINAPI GdipGetClipBounds(GPOBJ g, REAL *r);
IMPORT DWORD WINAPI GdipGetVisibleClipBounds(GPOBJ g, REAL *r);
IMPORT DWORD WINAPI GdipCreateMatrix(GPOBJ *m);
IMPORT DWORD WINAPI GdipGetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipGetMatrixElements(GPOBJ m, REAL *e);
static DWORD pixels[256];
static GPOBJ g, image, brush, matrix;
static void num(DWORD v) { say(" "); say_hex(v); }
static void look(const char *tag) {
    REAL e[6], r[4] = {0, 0, 0, 0}, s = 0;
    int unit = 0, i, x, y;
    say(tag);
    GdipGetWorldTransform(g, matrix); GdipGetMatrixElements(matrix, e); say(" w"); for (i = 0; i < 6; i++) num(e[i]);
    GdipGetPageUnit(g, &unit); GdipGetPageScale(g, &s); say(" p"); num((DWORD)unit); num(s);
    GdipGetClipBounds(g, r); say(" c"); for (i = 0; i < 4; i++) num(r[i]);
    GdipGetVisibleClipBounds(g, r); say(" v"); for (i = 0; i < 4; i++) num(r[i]);
    for (i = 0; i < 256; i++) pixels[i] = 0;
    say(" f "); say_status(GdipFillRectangleI(g, brush, 1, 1, 2, 2));
    for (y = 0; y < 16; y++) { DWORD bits = 0; for (x = 0; x < 16; x++) if (pixels[y * 16 + x]) bits |= 1u << x; num(bits); }
    end_line();
}
static void begin_in(const char *tag) { DWORD s = 0; GdipBeginContainer2(g, &s); look(tag); GdipEndContainer(g, s); }
void entry(void) {
    DWORD token = gp_start(), a = 0, b = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(16, 16, 64, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreateSolidFill(0xffffffff, &brush);
    GdipCreateMatrix(&matrix);
    GdipTranslateWorldTransform(g, 0x40400000, 0x40000000, 0);
    look("translate"); begin_in("in-translate");
    GdipScaleWorldTransform(g, 0x40000000, 0x40400000, 0);
    look("scale"); begin_in("in-scale");
    GdipBeginContainer2(g, &a);
    GdipTranslateWorldTransform(g, 0x3f800000, 0x3f800000, 0);
    look("in-own"); begin_in("nested");
    GdipResetWorldTransform(g); look("in-reset");
    GdipEndContainer(g, a);
    look("after");
    GdipResetWorldTransform(g);
    GdipSetPageScale(g, 0x40000000);
    look("page2"); begin_in("in-page2");
    GdipSetPageScale(g, 0x3f800000);
    GdipSetPageUnit(g, 6);
    GdipSetPageScale(g, 0x40000000);
    look("mm"); begin_in("in-mm");
    GdipTranslateWorldTransform(g, 0x3f800000, 0x3f800000, 0);
    look("mm-t"); begin_in("in-mm-t");
    GdipSetPageUnit(g, 2);
    GdipSetPageScale(g, 0x3f800000);
    GdipResetWorldTransform(g);
    GdipTranslateWorldTransform(g, 0x3f000000, 0x3f000000, 0);
    look("half"); begin_in("in-half");
    GdipBeginContainer2(g, &b); GdipTranslateWorldTransform(g, 0x3f000000, 0x3f000000, 0); look("half-half");
    GdipEndContainer(g, b);
    GdipResetWorldTransform(g);
    GdipSetClipRectI(g, 2, 2, 5, 5, 0);
    GdipTranslateWorldTransform(g, 0x40000000, 0x3f800000, 0);
    look("clip-t"); begin_in("in-clip-t");
    GdipBeginContainer2(g, &b); GdipSetClipRectI(g, 0, 0, 2, 3, 0); look("clip-in"); GdipResetWorldTransform(g); look("clip-in-reset");
    GdipEndContainer(g, b);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(0);
}
