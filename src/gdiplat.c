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

IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ o);
static DWORD area[48 * 40];
static void one(const U16 *face, DWORD size, DWORD code) {
    GPOBJ family = 0, font = 0, format = 0, image = 0, g = 0, brush = 0;
    static const REAL AT[4] = {0, 0, 0, 0};
    REAL box[4] = {0, 0, 0, 0};
    U16 text[2];
    int fitted = 0, lines = 0, x, y, x0 = 99, y0 = 99, x1 = -1, y1 = -1;
    DWORD i, hash = 2166136261u;
    text[0] = (U16)code; text[1] = 0;
    for (i = 0; i < 48 * 40; i++) area[i] = 0xffffffff;
    GdipCreateFontFamilyFromName(face, 0, &family);
    GdipCreateFont(family, size, 0, 2, &font);
    GdipStringFormatGetGenericTypographic(&format);
    GdipCreateBitmapFromScan0(48, 40, 192, 0x26200a, (PIXEL_BYTE *)area, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetTextRenderingHint(g, 1);
    GdipCreateSolidFill(0xff000000, &brush);
    GdipMeasureString(g, text, -1, font, AT, format, box, &fitted, &lines);
    GdipDrawString(g, text, -1, font, AT, format, brush);
    for (y = 0; y < 40; y++) for (x = 0; x < 48; x++) if ((area[y * 48 + x] & 0xff) < 128) {
        if (x < x0) x0 = x; if (y < y0) y0 = y; if (x > x1) x1 = x; if (y > y1) y1 = y;
    }
    for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) hash = (hash ^ ((area[y * 48 + x] & 0xff) < 128)) * 16777619u;
    say("c "); say_hex(code); say(" "); say_hex(*(DWORD *)&box[2]); say(" "); say_hex(*(DWORD *)&box[3]);
    say(" "); say_hex((DWORD)x0); say(" "); say_hex((DWORD)y0); say(" "); say_hex((DWORD)x1); say(" "); say_hex((DWORD)y1); say(" "); say_hex(hash); end_line();
    for (y = y0; y <= y1; y++) { char row[50]; for (x = 0; x < 24; x++) row[x] = (area[y * 48 + x] & 0xff) < 128 ? '#' : '.'; row[24] = 0; say(" r "); say(row); end_line(); }
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
    GdipDeleteFont(font);
    GdipDeleteFontFamily(family);
    GdipDeleteBrush(brush);
}

void entry(void) {
    static const U16 *FACES[3] = {u"Segoe UI", u"Microsoft Sans Serif", u"Verdana"};
    static const DWORD SIZES[10] = {0x41000000, 0x41100000, 0x41300000, 0x41400000, 0x41500000, 0x41800000, 0x41880000, 0x41a00000, 0x41c00000, 0x42000000};
    static const U16 LIST[][3] = {{0,0,0x27},{0,0,0x2d},{0,0,0x35},{0,0,0x49},{0,0,0x6c},{0,4,0x41},{0,5,0x23},{1,0,0x25},{1,0,0x4b},{1,0,0x73},{1,1,0x7a},{1,2,0x4d},{1,4,0x4e},{1,5,0x6d},{1,7,0x23},{1,7,0x2f},{1,8,0x56},{2,0,0x25},{2,0,0x3c},{2,2,0x2f},{2,3,0x36},{2,5,0x4b},{2,7,0x41},{2,9,0x37}};
    DWORD token, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (i = 0; i < sizeof LIST / sizeof LIST[0]; i++) {
        say("k "); say_hex(i); say(" ");
        one(FACES[LIST[i][0]], SIZES[LIST[i][1]], LIST[i][2]);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
