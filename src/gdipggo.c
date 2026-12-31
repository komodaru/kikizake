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
IMPORT GPOBJ WINAPI CreateCompatibleDC(GPOBJ);
IMPORT void *WINAPI CreateDIBSection(GPOBJ, const void *, DWORD, void **, void *, DWORD);
IMPORT void *WINAPI SelectObject(GPOBJ, void *);
IMPORT void *WINAPI CreateFontW(int, int, int, int, int, DWORD, DWORD, DWORD, DWORD, DWORD, DWORD, DWORD, DWORD, const U16 *);
IMPORT int WINAPI TextOutW(GPOBJ, int, int, const U16 *, int);
IMPORT int WINAPI GdiFlush(void);
static void one(const U16 *face, DWORD size, DWORD code) {
    static DWORD info[10] = {40, 48, (DWORD)-40, 0x00200001, 0, 0, 0, 0, 0, 0};
    static void *bits = 0; static GPOBJ dc = 0;
    static const DWORD PX[10] = {8, 9, 11, 12, 13, 16, 17, 20, 24, 32};
    static const DWORD SZ[10] = {0x41000000, 0x41100000, 0x41300000, 0x41400000, 0x41500000, 0x41800000, 0x41880000, 0x41a00000, 0x41c00000, 0x42000000};
    U16 text[2];
    int x, y, x0 = 99, y0 = 99, x1 = -1, y1 = -1, px = 0, n;
    DWORD i, hash = 2166136261u, *area_bits;
    for (n = 0; n < 10; n++) if (SZ[n] == size) px = (int)PX[n];
    if (!dc) { dc = CreateCompatibleDC(0); SelectObject(dc, CreateDIBSection(dc, info, 0, &bits, 0, 0)); }
    area_bits = (DWORD *)bits;
    text[0] = (U16)code; text[1] = 0;
    for (i = 0; i < 48 * 40; i++) area_bits[i] = 0xffffffff;
    SelectObject(dc, CreateFontW(-px, 0, 0, 0, 400, 0, 0, 0, 0, 0, 0, 3, 0, face));
    TextOutW(dc, 4, 2, text, 1);
    GdiFlush();
    for (y = 0; y < 40; y++) for (x = 0; x < 48; x++) if ((area_bits[y * 48 + x] & 0xff) < 128) {
        if (x < x0) x0 = x; if (y < y0) y0 = y; if (x > x1) x1 = x; if (y > y1) y1 = y;
    }
    for (y = y0; y <= y1; y++) for (x = x0; x <= x1; x++) hash = (hash ^ ((area_bits[y * 48 + x] & 0xff) < 128)) * 16777619u;
    say("c "); say_hex(code); say(" "); say_hex((DWORD)x0); say(" "); say_hex((DWORD)y0); say(" "); say_hex((DWORD)x1); say(" "); say_hex((DWORD)y1); say(" "); say_hex(hash); end_line();
    for (y = y0; y <= y1; y++) { char row[50]; for (x = 0; x < 24; x++) row[x] = (area_bits[y * 48 + x] & 0xff) < 128 ? '#' : '.'; row[24] = 0; say(" r "); say(row); end_line(); }
    gp_flush();
}
void entry(void) {
    static const U16 *FACES[3] = {u"Segoe UI", u"Microsoft Sans Serif", u"Verdana"};
    static const DWORD SIZES[10] = {0x41000000, 0x41100000, 0x41300000, 0x41400000, 0x41500000, 0x41800000, 0x41880000, 0x41a00000, 0x41c00000, 0x42000000};
    static const U16 LIST[][3] = {{0,0,0x27},{0,0,0x2d},{0,0,0x35},{0,0,0x49},{0,0,0x6c},{0,4,0x41},{0,5,0x23},{1,0,0x25},{1,0,0x4b},{1,0,0x73},{1,1,0x7a},{1,2,0x4d},{1,4,0x4e},{1,5,0x6d},{1,7,0x23},{1,7,0x2f},{1,8,0x56},{2,0,0x25},{2,0,0x3c},{2,2,0x2f},{2,3,0x36},{2,5,0x4b},{2,7,0x41},{2,9,0x37}};
    DWORD token, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = 0;
    for (i = 0; i < sizeof LIST / sizeof LIST[0]; i++) {
        say("k "); say_hex(i); say(" ");
        one(FACES[LIST[i][0]], SIZES[LIST[i][1]], LIST[i][2]);
    }
    gp_flush();
    ExitProcess(42);
}
