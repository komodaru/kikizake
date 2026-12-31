#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
/* 書体に無い字をどの書体で描くかを調べる。 */
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ family, REAL size, int style, int unit, GPOBJ *font);
IMPORT DWORD WINAPI GdipStringFormatGetGenericTypographic(GPOBJ *format);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, REAL *out_rect, int *fitted, int *lines);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *brush);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ g, int hint);

static DWORD area[96 * 40];

static DWORD SIZE = 0x41800000;
static void one(const U16 *face, DWORD index, const U16 *text, DWORD which, int typographic) {
    GPOBJ family = 0, font = 0, format = 0, image = 0, g = 0, brush = 0;
    static const REAL AT[4] = {0, 0, 0, 0};
    REAL box[4] = {0, 0, 0, 0};
    int fitted = 0, lines = 0, x, y;
    DWORD i, st, st2;
    for (i = 0; i < 96 * 40; i++) area[i] = 0xffffffff;
    GdipCreateFontFamilyFromName(face, 0, &family);
    GdipCreateFont(family, SIZE, 0, 2, &font);
    if (typographic) GdipStringFormatGetGenericTypographic(&format);
    GdipCreateBitmapFromScan0(96, 40, 384, 0x26200a, (PIXEL_BYTE *)area, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetTextRenderingHint(g, 1);
    GdipCreateSolidFill(0xff000000, &brush);
    st = GdipMeasureString(g, text, -1, font, AT, format, box, &fitted, &lines);
    st2 = GdipDrawString(g, text, -1, font, AT, format, brush);
    say("c "); say_hex(index); say(" "); say_hex(which); say(" "); say_hex((DWORD)typographic); say(" "); say_hex(st); say(" "); say_hex(st2);
    for (i = 0; i < 4; i++) { say(" "); say_hex(*(DWORD *)&box[i]); }
    say(" "); say_hex((DWORD)fitted);
    end_line();
    for (y = 0; y < 40; y++) {
        char row[98];
        for (x = 0; x < 96; x++) row[x] = (area[y * 96 + x] & 0xff) < 128 ? '#' : '.';
        row[96] = 0;
        say(" r "); say(row); end_line();
    }
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
}

void entry(void) {
    static const U16 *BASES[6] = {u"Verdana", u"Segoe UI", u"Microsoft Sans Serif", u"MS Gothic", u"MS UI Gothic", u"Meiryo"};
    static const U16 *TEXTS[10] = {u"A\x6f22g", u"\x6f22\x2190\x6f22", u"\x2190\x6f22", u"\x3042\x2025", u"a\x2016" u"b", u"\x1e00", u"\x203b", u"\x3041\x2160", u"\x6f22 \x6f22", u"\x2025\x3042"};
    DWORD token, b, t;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (b = 0; b < 6; b++) for (t = 0; t < 10; t++) {
        one(BASES[b], b, TEXTS[t], t, 1);
    }
    for (b = 0; b < 3; b++) for (t = 0; t < 4; t++) one(BASES[b], 16 + b, TEXTS[t], t, 0);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
