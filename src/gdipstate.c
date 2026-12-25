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
IMPORT DWORD WINAPI GdipSetCompositingQuality(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipGetCompositingQuality(GPOBJ g, int *v);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipGetInterpolationMode(GPOBJ g, int *v);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipGetTextRenderingHint(GPOBJ g, int *v);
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
    { int q = 0x55, ip = 0x55, h = 0x55; GdipGetCompositingQuality(g, &q); GdipGetInterpolationMode(g, &ip); GdipGetTextRenderingHint(g, &h); num((DWORD)q); num((DWORD)ip); num((DWORD)h); }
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
#define SET() GdipTranslateWorldTransform(g, 0x3f800000, 0x40000000, 0); GdipSetSmoothingMode(g, 4); GdipSetPageUnit(g, 2); GdipSetPageScale(g, 0x40000000); GdipSetTextContrast(g, 7); GdipSetRenderingOrigin(g, 3, 4); GdipSetCompositingQuality(g, 2); GdipSetInterpolationMode(g, 7); GdipSetTextRenderingHint(g, 4)
    SET();
    show("set");
    GdipBeginContainer2(g, &d);
    show("begin2");
    GdipEndContainer(g, d);
    show("end2");
    GdipBeginContainer(g, dst, src, 2, &d);
    show("begin-rect");
    GdipEndContainer(g, d);
    show("end-rect");
    GdipSaveGraphics(g, &a);
    say("ids"); num(a);
    GdipBeginContainer2(g, &b);
    num(b);
    GdipSaveGraphics(g, &c);
    num(c);
    end_line();
    GdipSetSmoothingMode(g, 3);
    status("end-with-save-id-outer", GdipEndContainer(g, a));
    show("s1");
    GdipResetWorldTransform(g); GdipSetSmoothingMode(g, 3); GdipSetRenderingOrigin(g, 0, 0);
    GdipSaveGraphics(g, &a);
    GdipSetRenderingOrigin(g, 5, 5);
    GdipBeginContainer2(g, &b);
    GdipSetRenderingOrigin(g, 6, 6);
    status("restore-container-id", GdipRestoreGraphics(g, b));
    show("s2");
    status("end-again", GdipEndContainer(g, b));
    show("s3");
    GdipBeginContainer2(g, &b);
    GdipSetRenderingOrigin(g, 7, 7);
    status("end-outer-save", GdipRestoreGraphics(g, a));
    show("s4");
    GdipSaveGraphics(g, &a);
    GdipSetRenderingOrigin(g, 8, 8);
    status("end-container-save-id", GdipEndContainer(g, a));
    show("s5");
    say("counter"); GdipSaveGraphics(g, &a); num(a); GdipRestoreGraphics(g, a); GdipSaveGraphics(g, &a); num(a); end_line();
    GdipDeleteGraphics(g);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
