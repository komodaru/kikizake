/* SourceCopy の下の文字の画素を測る。 */
#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdipfam.h"

IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFromHDC(void *dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateLineBrushI(const int *from, const int *to, DWORD first, DWORD second, int wrap, GPOBJ *brush);
IMPORT DWORD WINAPI GdipCreateTexture(GPOBJ image, int wrap, GPOBJ *brush);
IMPORT DWORD WINAPI GdipCreateHatchBrush(int style, DWORD fore, DWORD back, GPOBJ *brush);
IMPORT DWORD WINAPI GdipSetCompositingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipGetCompositingMode(GPOBJ g, int *mode);
IMPORT DWORD WINAPI GdipSetCompositingQuality(GPOBJ g, int quality);
IMPORT DWORD WINAPI GdipGraphicsClear(GPOBJ g, DWORD color);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipFillRectangle(GPOBJ g, GPOBJ brush, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ pen, int x0, int y0, int x1, int y1);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ family, REAL size, int style, int unit, GPOBJ *font);
IMPORT DWORD WINAPI GdipStringFormatGetGenericTypographic(GPOBJ *format);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ g, int hint);
IMPORT DWORD WINAPI GdipSaveGraphics(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipRestoreGraphics(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipBeginContainer2(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipEndContainer(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int combine);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT void *WINAPI CreateCompatibleDC(void *dc);
IMPORT void *WINAPI CreateDIBSection(void *dc, const void *info, DWORD usage, void **bits, void *section, DWORD offset);
IMPORT void *WINAPI SelectObject(void *dc, void *object);


static void number(const char *name, DWORD value) { say(name); say_hex(value); }

IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int combine);
static void draw(int size, int hint, const U16 *word, REAL left, REAL top, int mode) {
    GPOBJ family = 0, font = 0, format = 0, image = new_bitmap(64, 48, ARGB), g = 0, brush = 0;
    REAL rect[4] = {0, 0, 0, 0};
    DWORD status, color = 0;
    int x;
    rect[0] = left; rect[1] = top;
    GdipCreateFontFamilyFromName(u"MS Gothic", 0, &family);
    GdipCreateFont(family, size == 12 ? 0x41400000 : size == 20 ? 0x41a00000 : 0x42100000, 0, 2, &font);
    GdipStringFormatGetGenericTypographic(&format);
    GdipGetImageGraphicsContext(image, &g);
    GdipGraphicsClear(g, 0xc00000ff);
    GdipCreateSolidFill(0x80ff8040, &brush);
    GdipSetTextRenderingHint(g, hint);
    GdipSetCompositingMode(g, mode);
    status = GdipDrawString(g, word, -1, font, rect, format, brush);
    number("t ", (DWORD)size); number(" ", (DWORD)hint); number(" ", (DWORD)mode); number(" ", status); end_line();
    for (x = 0; x < 64 * 48; x++) {
        GdipBitmapGetPixel(image, x % 64, x / 64, &color);
        if (color == 0xc00000ff) say("."); else { say(":"); say_hex(color); }
        if (x % 64 == 63) end_line();
    }
    GdipDeleteGraphics(g);
}

static void texts(void) {
    int mode;
    for (mode = 1; mode >= 0; mode--) {
        draw(20, 1, u"Wy", 0, 0, mode);
        draw(20, 1, u"AVATA", 0, 0, mode);
        draw(36, 1, u"Wy", 0, 0, mode);
        draw(12, 4, u"Wy", 0xc0400000, 0x42200000, mode);
        draw(20, 2, u"Wy", 0, 0, mode);
    }
}

void entry(void) {
    DWORD token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    say("gdipmodev: start"); end_line();
    token = gp_start();
    texts();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
