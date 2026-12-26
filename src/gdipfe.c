#include "gdiplus.h"
#include "gdipfam.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ family, REAL size, int style, int unit, GPOBJ *font);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *brush);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ g, int hint);
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, REAL *out_rect, int *fitted, int *lines);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
static DWORD mine[32 * 32];
void entry(void) {
    static const REAL AT[4] = {0, 0, 0, 0};
    DWORD token; int h, n;
    GPOBJ family = 0, font = 0, g = 0, image = 0, brush = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    GdipCreateFontFamilyFromName(u"MS Gothic", 0, &family);
    GdipCreateFont(family, 0x41600000, 0, 2, &font);
    GdipCreateSolidFill(0xffff0000, &brush);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x22009, (PIXEL_BYTE *)mine, &image);
    GdipGetImageGraphicsContext(image, &g);
    SetLastError(MARK);
    {
        static const U16 *const NAMES[4] = {u"MS Gothic", u"MS PGothic", u"MS UI Gothic", u"Arial"};
        REAL box[4];
        say("empty "); say_status(GdipDrawString(g, u"", -1, font, AT, 0, brush)); end_line();
        for (n = 0; n < 4; n++) {
            GPOBJ fam2 = 0, font2 = 0;
            int k;
            GdipCreateFontFamilyFromName(NAMES[n], 0, &fam2);
            say("family "); say_status(0); end_line();
            GdipCreateFont(fam2, 0x41600000, 0, 2, &font2);
            say("font "); say_status(0); end_line();
            for (k = 0; k < 2; k++) {
                say("measure "); say_status(GdipMeasureString(g, u"Ag", -1, font2, AT, 0, box, 0, 0)); end_line();
                say("draw "); say_status(GdipDrawString(g, u"Ag", -1, font2, AT, 0, brush)); end_line();
            }
        }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
