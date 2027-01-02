#include "gdiplus.h"
typedef unsigned short U16;
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFontFamilyFromName(const U16 *name, GPOBJ collection, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ family, REAL size, int style, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, REAL *box, int *fitted, int *lines);
IMPORT void WINAPI SetLastError(DWORD code);
IMPORT DWORD WINAPI GetLastError(void);
static DWORD px[64 * 32];
static const REAL AT[4] = {0, 0, 0, 0};
static GPOBJ g, brush;
static void step(const char *name, const char *what, DWORD s) {
    say(name); say(" "); say(what); say(" "); say_dec(s); say(" "); say_dec(GetLastError()); end_line();
    SetLastError(0xabcd);
}
static void font(const char *name, const U16 *face, int style) {
    GPOBJ family = 0, f = 0; REAL box[4];
    SetLastError(0xabcd);
    step(name, "family", GdipCreateFontFamilyFromName(face, 0, &family));
    if (!family) return;
    step(name, "font", GdipCreateFont(family, 0x41400000u, style, 2, &f));
    step(name, "measure", GdipMeasureString(g, u"Ag", -1, f, AT, 0, box, 0, 0));
    step(name, "draw", GdipDrawString(g, u"Ag", -1, f, AT, 0, brush));
    step(name, "draw2", GdipDrawString(g, u"Ag", -1, f, AT, 0, brush));
}
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    GPOBJ image = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(64, 32, 256, 0x26200a, px, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreateSolidFill(0xff000000u, &brush);
    font("gothic", u"MS Gothic", 0);
    font("pgothic", u"MS PGothic", 0);
    font("mincho", u"MS Mincho", 0);
    font("gothic2", u"MS Gothic", 0);
    font("ui", u"MS UI Gothic", 0);
    font("meiryo", u"Meiryo", 0);
    font("meiryob", u"Meiryo", 1);
    font("yu", u"Yu Gothic", 0);
    font("segoe", u"Segoe UI", 0);
    font("arial", u"Arial", 0);
    font("arialb", u"Arial", 1);
    font("tahoma", u"Tahoma", 0);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
