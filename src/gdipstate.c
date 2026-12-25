#define OUT_HELD 16384
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipSaveGraphics(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipRestoreGraphics(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipBeginContainer2(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipBeginContainer(GPOBJ g, const REAL *dst, const REAL *src, int unit, DWORD *state);
IMPORT DWORD WINAPI GdipEndContainer(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipCreateMatrix(GPOBJ *m);
IMPORT DWORD WINAPI GdipGetMatrixElements(GPOBJ m, REAL *e);
IMPORT DWORD WINAPI GdipGetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipRotateWorldTransform(GPOBJ g, REAL a, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipGetSmoothingMode(GPOBJ g, int *v);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipGetPageUnit(GPOBJ g, int *v);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ g, REAL v);
IMPORT DWORD WINAPI GdipGetPageScale(GPOBJ g, REAL *v);
IMPORT DWORD WINAPI GdipSetTextContrast(GPOBJ g, DWORD v);
IMPORT DWORD WINAPI GdipGetTextContrast(GPOBJ g, DWORD *v);
IMPORT DWORD WINAPI GdipSetRenderingOrigin(GPOBJ g, int x, int y);
IMPORT DWORD WINAPI GdipGetRenderingOrigin(GPOBJ g, int *x, int *y);
static GPOBJ image, g, m;
static DWORD pixels[256];
static void num(DWORD v) { say(" "); say_hex(v); }
static void show(const char *tag) {
    REAL e[6] = {0, 0, 0, 0, 0, 0}, scale = 0x55;
    int s = 0x55, u = 0x55, x = 0x55, y = 0x55, i;
    DWORD c = 0x55;
    say(tag);
    GdipGetWorldTransform(g, m);
    GdipGetMatrixElements(m, e);
    for (i = 0; i < 6; i++) num(e[i]);
    GdipGetSmoothingMode(g, &s);
    GdipGetPageUnit(g, &u);
    GdipGetPageScale(g, &scale);
    GdipGetTextContrast(g, &c);
    GdipGetRenderingOrigin(g, &x, &y);
    num((DWORD)s); num((DWORD)u); num(scale); num(c); num((DWORD)x); num((DWORD)y);
    end_line();
}
static void status(const char *tag, DWORD st) { say(tag); say("="); say_status(st); end_line(); }
static void state(const char *tag, DWORD st, DWORD id) { say(tag); say("="); say_status(st); num(id); end_line(); }
void entry(void) {
    DWORD token = gp_start();
    DWORD a = 0xdead, b = 0xdead, c = 0xdead, d = 0xdead, z = 0xdead;
    REAL dst[4] = {0x41200000, 0x41a00000, 0x42c80000, 0x42c80000}, src[4] = {0, 0, 0x42480000, 0x42480000};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(16, 16, 64, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreateMatrix(&m);
    show("fresh");
    state("save-null-g", GdipSaveGraphics(NULL, &z), z);
    status("save-null-out", GdipSaveGraphics(g, NULL));
    state("save-a", GdipSaveGraphics(g, &a), a);
    GdipTranslateWorldTransform(g, 0x3f800000, 0x40000000, 0);
    GdipSetSmoothingMode(g, 4); GdipSetPageUnit(g, 2); GdipSetPageScale(g, 0x40000000); GdipSetTextContrast(g, 7); GdipSetRenderingOrigin(g, 3, 4);
    show("after-a");
    state("save-b", GdipSaveGraphics(g, &b), b);
    GdipScaleWorldTransform(g, 0x40000000, 0x40400000, 0);
    show("after-b");
    state("save-c", GdipSaveGraphics(g, &c), c);
    status("restore-b", GdipRestoreGraphics(g, b));
    show("restored-b");
    status("restore-c-after-b", GdipRestoreGraphics(g, c));
    status("restore-b-again", GdipRestoreGraphics(g, b));
    status("restore-0", GdipRestoreGraphics(g, 0));
    status("restore-junk", GdipRestoreGraphics(g, 0x12345));
    status("restore-a", GdipRestoreGraphics(g, a));
    show("restored-a");
    status("end-junk", GdipEndContainer(g, a));
    state("begin2", GdipBeginContainer2(g, &d), d);
    show("in-2");
    GdipTranslateWorldTransform(g, 0x40a00000, 0x40a00000, 0);
    GdipSetSmoothingMode(g, 4); GdipSetRenderingOrigin(g, 1, 2);
    show("in-2-moved");
    state("save-in", GdipSaveGraphics(g, &z), z);
    status("end2", GdipEndContainer(g, d));
    show("after-end");
    status("restore-in-after-end", GdipRestoreGraphics(g, z));
    status("end2-again", GdipEndContainer(g, d));
    GdipResetWorldTransform(g);
    GdipRotateWorldTransform(g, 0x42b40000, 0);
    show("rot90");
    state("begin", GdipBeginContainer(g, dst, src, 2, &d), d);
    show("in-rect");
    status("end", GdipEndContainer(g, d));
    show("after-rect");
    status("begin-null-dst", GdipBeginContainer(g, NULL, src, 2, &d));
    status("begin-bad-unit", GdipBeginContainer(g, dst, src, 1, &d));
    status("begin-unit0", GdipBeginContainer(g, dst, src, 0, &d));
    GdipDeleteGraphics(g);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
