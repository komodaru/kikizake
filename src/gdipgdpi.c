/* 画面と違う解像度の絵の Graphics で、長さの単位がどう変わるかを測るゲスト。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipBitmapSetResolution(GPOBJ image, REAL x, REAL y);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *graphics);
IMPORT DWORD WINAPI GdipGetDpiX(GPOBJ graphics, REAL *dpi);
IMPORT DWORD WINAPI GdipGetDpiY(GPOBJ graphics, REAL *dpi);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ graphics, DWORD unit);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipFillRectangle(GPOBJ graphics, GPOBJ brush, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipCreateFontFamilyFromName(const unsigned short *name, GPOBJ collection, GPOBJ *family);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ family, REAL size, int style, int unit, GPOBJ *font);
IMPORT DWORD WINAPI GdipGetFontHeight(GPOBJ font, GPOBJ graphics, REAL *height);
#define W 64
#define H 64
static DWORD px[H][W];
static void bounds(void) {
    int x, y, x0 = W, x1 = 0, y0 = H, y1 = 0;
    for (y = 0; y < H; y++) for (x = 0; x < W; x++) if (px[y][x] != 0) { if (x < x0) x0 = x; if (x + 1 > x1) x1 = x + 1; if (y < y0) y0 = y; if (y + 1 > y1) y1 = y + 1; px[y][x] = 0; }
    say(" "); say_dec(x0); say(" "); say_dec(y0); say(" "); say_dec(x1); say(" "); say_dec(y1);
}
void entry(void) {
    static const DWORD dpis[][2] = {{0x42c00000, 0x42c00000}, {0x43400000, 0x43900000}, {0x42900000, 0x42900000}};
    DWORD token, k, u, s, h, v;
    GPOBJ image, graphics, brush, family, font;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    GdipCreateSolidFill(0xff000000u, &brush);
    GdipCreateFontFamilyFromName(u"Arial", NULL, &family);
    for (k = 0; k < 3; k++) {
        GdipCreateBitmapFromScan0(W, H, W * 4, 0x26200a, (PIXEL_BYTE *)px, &image);
        GdipBitmapSetResolution(image, dpis[k][0], dpis[k][1]);
        GdipGetImageGraphicsContext(image, &graphics);
        h = v = 0; GdipGetDpiX(graphics, (REAL *)&h); GdipGetDpiY(graphics, (REAL *)&v);
        say("dpi "); say_hex(h); say(" "); say_hex(v); end_line();
        GdipBitmapSetResolution(image, 0x43960000, 0x43960000);
        h = 0; GdipGetDpiX(graphics, (REAL *)&h); say("later "); say_hex(h); end_line();
        for (u = 0; u <= 6; u++) {
            s = GdipSetPageUnit(graphics, u);
            say("unit "); say_dec(u); say(" set="); say_dec(s);
            /* 単位に合わせた大きさ: 画素と表示は 20、他は小さい値 */
            {
                static const DWORD sizes[] = {0x41a00000, 0x41a00000, 0x41a00000, 0x41800000, 0x3e800000, 0x41c00000, 0x40c80000};
                GdipFillRectangle(graphics, brush, 0, 0, sizes[u], sizes[u]);
            }
            bounds(); end_line(); gp_flush();
        }
        GdipSetPageUnit(graphics, 2);
        {
            static const int units[] = {0, 2, 3, 4, 5, 6};
            DWORD i;
            for (i = 0; i < 6; i++) {
                font = NULL;
                s = GdipCreateFont(family, 0x41400000, 0, units[i], &font);
                h = 0; GdipGetFontHeight(font, graphics, (REAL *)&h);
                say("font "); say_dec(units[i]); say(" "); say_dec(s); say(" "); say_hex(h); end_line();
            }
        }
        gp_flush();
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
