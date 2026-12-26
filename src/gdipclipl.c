/*
 * GDI+ の切り抜きを確かめる。組み合わせ方ごとの塗った画素 (行ごとの列の位置と値の和)、端数のある長方形、
 * 変換の下で設定した切り抜き、ずらし、保存と入れ物、切り抜きの中の文字、範囲と空かの問い合わせを出す。
 */
#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipSaveGraphics(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipRestoreGraphics(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipBeginContainer2(GPOBJ g, DWORD *state);
IMPORT DWORD WINAPI GdipEndContainer(GPOBJ g, DWORD state);
IMPORT DWORD WINAPI GdipSetClipRect(GPOBJ g, REAL x, REAL y, REAL w, REAL h, int mode);
IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int mode);
IMPORT DWORD WINAPI GdipResetClip(GPOBJ g);
IMPORT DWORD WINAPI GdipTranslateClip(GPOBJ g, REAL x, REAL y);
IMPORT DWORD WINAPI GdipGetClipBounds(GPOBJ g, REAL *r);
IMPORT DWORD WINAPI GdipGetVisibleClipBounds(GPOBJ g, REAL *r);
IMPORT DWORD WINAPI GdipIsClipEmpty(GPOBJ g, int *v);
IMPORT DWORD WINAPI GdipIsVisibleClipEmpty(GPOBJ g, int *v);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD c, GPOBJ *b);
IMPORT DWORD WINAPI GdipFillRectangle(GPOBJ g, GPOBJ b, REAL x, REAL y, REAL w, REAL h);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD c, REAL w, int unit, GPOBJ *p);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ g, GPOBJ p, int x1, int y1, int x2, int y2);
IMPORT DWORD WINAPI GdipCreateFontFamilyFromName(const unsigned short *name, GPOBJ collection, GPOBJ *family);
IMPORT DWORD WINAPI GdipCreateFont(GPOBJ family, REAL size, int style, int unit, GPOBJ *font);
IMPORT DWORD WINAPI GdipDeleteFont(GPOBJ font);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ g, int v);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ g, const unsigned short *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
static GPOBJ g, image, brush, pen;
static DWORD pixels[256];
static void num(DWORD v) { say(" "); say_hex(v); }
static void wipe(void) { int i; for (i = 0; i < 256; i++) pixels[i] = 0; }
/* 画素の列の位置と、行ごとの値の和 */
static void draw(const char *tag) {
    int x, y;
    wipe();
    say(tag); say(" "); say_status(GdipFillRectangle(g, brush, 0, 0, 0x41800000, 0x41800000));
    for (y = 0; y < 16; y++) { DWORD bits = 0, sum = 0; for (x = 0; x < 16; x++) { DWORD p = pixels[y * 16 + x]; if (p) bits |= 1u << x; sum = sum * 31 + p; } num(bits); num(sum); }
    end_line();
    wipe();
    say(tag); say(" line "); say_status(GdipDrawLineI(g, pen, 0, 0, 15, 12));
    for (y = 0; y < 16; y++) { DWORD bits = 0; for (x = 0; x < 16; x++) if (pixels[y * 16 + x]) bits |= 1u << x; num(bits); }
    end_line();
}
static void show(const char *tag, DWORD st) {
    REAL r[4] = {1, 2, 3, 4};
    int e = 7, v = 7, i;
    say(tag); say(" "); say_status(st);
    say(" bounds "); say_status(GdipGetClipBounds(g, r)); for (i = 0; i < 4; i++) num(r[i]);
    say(" visible "); say_status(GdipGetVisibleClipBounds(g, r)); for (i = 0; i < 4; i++) num(r[i]);
    GdipIsClipEmpty(g, &e); GdipIsVisibleClipEmpty(g, &v); num((DWORD)e); num((DWORD)v);
    end_line();
}
static const int LINES[12][4] = {
    {0, 0, 15, 12}, {15, 12, 0, 0}, {0, 12, 15, 0}, {0, 0, 12, 15}, {12, 15, 0, 0}, {1, 2, 14, 7},
    {0, 7, 15, 8}, {7, 0, 8, 15}, {0, 0, 15, 15}, {2, 3, 13, 9}, {13, 3, 2, 14}, {-7, -3, 30, 19},
};
void entry(void) {
    DWORD token = gp_start();
    static DWORD whole[256];
    DWORD n, x0, y0, w, h;
    int i, x, y;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(16, 16, 64, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreateSolidFill(0xffffffff, &brush);
    GdipCreatePen1(0xffffffff, 0x3f800000, 0, &pen);
    for (n = 0; n < 12; n++) {
        const int *l = LINES[n];
        DWORD bad = 0, shown = 0, ins = 0, insbad = 0, aps = 0, apsbad = 0;
        GdipResetClip(g);
        wipe();
        GdipDrawLineI(g, pen, l[0], l[1], l[2], l[3]);
        for (i = 0; i < 256; i++) whole[i] = pixels[i];
        for (x0 = 0; x0 < 14; x0++) for (y0 = 0; y0 < 14; y0++) for (w = 1; w < 18; w += 2) for (h = 1; h < 18; h += 2) {
            DWORD diff = 0;
            GdipSetClipRectI(g, x0, y0, w, h, 0);
            wipe();
            GdipDrawLineI(g, pen, l[0], l[1], l[2], l[3]);
            for (y = 0; y < 16; y++) for (x = 0; x < 16; x++) {
                DWORD want = (x >= (int)x0 && x < (int)(x0 + w) && y >= (int)y0 && y < (int)(y0 + h)) ? whole[y * 16 + x] : 0;
                if (pixels[y * 16 + x] != want) diff++;
            }
            {
                int ax = l[0] < l[2] ? l[0] : l[2], bx = l[0] < l[2] ? l[2] : l[0], ay = l[1] < l[3] ? l[1] : l[3], by = l[1] < l[3] ? l[3] : l[1];
                int inside = ax >= (int)x0 && bx < (int)(x0 + w) && ay >= (int)y0 && by < (int)(y0 + h);
                int apart = bx < (int)x0 || ax >= (int)(x0 + w) || by < (int)y0 || ay >= (int)(y0 + h);
                if (inside) { ins++; if (diff) insbad++; }
                if (apart) { aps++; if (diff) apsbad++; }
            }
            if (diff) {
                bad++;
                if (shown < 3) { shown++; say("at"); num(n); num(x0); num(y0); num(w); num(h); num(diff); for (y = 0; y < 16; y++) { DWORD bits = 0; for (x = 0; x < 16; x++) if (pixels[y * 16 + x]) bits |= 1u << x; num(bits); } end_line(); }
            }
        }
        say("line"); num(n); num(bad); num(ins); num(insbad); num(aps); num(apsbad); for (y = 0; y < 16; y++) { DWORD bits = 0; for (x = 0; x < 16; x++) if (whole[y * 16 + x]) bits |= 1u << x; num(bits); } end_line();
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(0);
}
