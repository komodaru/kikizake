#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
/* 書体に無い仮名・漢字・全角の字を、代わりの書体で測って描く。 */
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ family, REAL size, int style, int unit, GPOBJ *font);
IMPORT DWORD WINAPI GdipStringFormatGetGenericTypographic(GPOBJ *format);
IMPORT DWORD WINAPI GdipCreateStringFormat(int flags, U16 language, GPOBJ *format);
IMPORT DWORD WINAPI GdipSetStringFormatAlign(GPOBJ format, int align);
IMPORT DWORD WINAPI GdipSetStringFormatTrimming(GPOBJ format, int trimming);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, REAL *out_rect, int *fitted, int *lines);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *brush);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ g, int hint);

static DWORD area[160 * 80];

static void one(DWORD index, const U16 *face, REAL size, const U16 *text, GPOBJ format, REAL width) {
    GPOBJ family = 0, font = 0, image = 0, g = 0, brush = 0;
    REAL at[4] = {0, 0, 0, 0};
    REAL box[4] = {0, 0, 0, 0};
    int fitted = 0, lines = 0, x, y;
    DWORD i, st, st2;
    at[2] = width;
    for (i = 0; i < 160 * 80; i++) area[i] = 0xffffffff;
    GdipCreateFontFamilyFromName(face, 0, &family);
    GdipCreateFont(family, size, 0, 2, &font);
    GdipCreateBitmapFromScan0(160, 80, 640, 0x26200a, (PIXEL_BYTE *)area, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetTextRenderingHint(g, 1);
    GdipCreateSolidFill(0xff000000, &brush);
    st = GdipMeasureString(g, text, -1, font, at, format, box, &fitted, &lines);
    st2 = GdipDrawString(g, text, -1, font, at, format, brush);
    say("c "); say_hex(index); say(" "); say_hex(st); say(" "); say_hex(st2);
    for (i = 0; i < 4; i++) { say(" "); say_hex(*(DWORD *)&box[i]); }
    say(" "); say_hex((DWORD)fitted); say(" "); say_hex((DWORD)lines);
    end_line();
    for (y = 0; y < 80; y++) {
        DWORD any = 0;
        for (x = 0; x < 160; x++) any |= (area[y * 160 + x] & 0xff) < 128;
        if (!any) continue;
        say(" r "); say_hex((DWORD)y);
        for (x = 0; x < 160; x += 32) {
            DWORD bits = 0, k;
            for (k = 0; k < 32; k++) bits |= (DWORD)((area[y * 160 + x + k] & 0xff) < 128) << k;
            say(" "); say_hex(bits);
        }
        end_line();
    }
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
}

void entry(void) {
    static const U16 *BASES[2] = {u"Segoe UI", u"MS UI Gothic"};
    static const U16 *TEXTS[7] = {
        u"A\x6f22\x5b57g", u"\x3053\x3093\x306b\x3061\x306f", u"\x30c6\x30ad\x30b9\x30c8\x3001\x3002", u"\xff21\xff22\xff11\xff12",
        u"\xff8a\xff9d\xff76\xff78", u"Sake \x306e\x65e5\x672c\x8a9e 123", u"\x300c\x53f0\x6240\x300d\x30fb\x30fc",
    };
    GPOBJ typographic = 0, centered = 0, dotted = 0;
    DWORD token, b, t, index = 0;
    static const DWORD BIG[3] = {0x4164cccd, 0x418ccccd, 0x41c1999a};
    static const DWORD SIZES[3] = {0x41500000, 0x41800000, 0x41b00000};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    GdipStringFormatGetGenericTypographic(&typographic);
    GdipCreateStringFormat(0, 0, &centered);
    GdipSetStringFormatAlign(centered, 1);
    GdipCreateStringFormat(0, 0, &dotted);
    GdipSetStringFormatTrimming(dotted, 3);
    for (b = 0; b < 2; b++) for (t = 0; t < 7; t++) {
        DWORD size = SIZES[t % 3];
        if (b == 1) size = BIG[t % 3];
        one(index++, BASES[b], *(REAL *)&size, TEXTS[t], typographic, 0);
        one(index++, BASES[b], *(REAL *)&size, TEXTS[t], 0, 0);
    }
    for (b = 0; b < 2; b++) {
        DWORD size = 0x41600000;
        static const U16 LONG[] = u"\x65e5\x672c\x8a9e\x306e\x9577\x3044\x6587\x7ae0\x3092\x6298\x308a\x8fd4\x3059\x3002\x6298\x308a\x8fd4\x3057\x3066\x63cf\x304f\x3002";
        one(index++, BASES[b], *(REAL *)&size, LONG, 0, 96);
        one(index++, BASES[b], *(REAL *)&size, LONG, centered, 130);
        one(index++, BASES[b], *(REAL *)&size, u"\x6771\x4eac\x90fd\x5343\x4ee3\x7530\x533a\x5343\x4ee3\x7530", dotted, 72);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
