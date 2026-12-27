#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageRectRectI(GPOBJ g, GPOBJ image, int dx, int dy, int dw, int dh, int sx, int sy, int sw, int sh, int unit, GPOBJ attributes, void *callback, void *data);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipCreateImageAttributes(GPOBJ *made);
IMPORT DWORD WINAPI GdipDisposeImageAttributes(GPOBJ attributes);
IMPORT DWORD WINAPI GdipSetImageAttributesColorMatrix(GPOBJ attributes, int type, int enable, const DWORD *matrix, const DWORD *gray, int flags);

static DWORD source[64], canvas[64 * 4];

// 8 画素の絵の一部 (sx, sw) を幅 dw に描き、行の画素を出す。
static void one(int mode, int sx, int sw, int dx, int dw, int down) {
    GPOBJ from = 0, image = 0, g = 0;
    int i; DWORD status;
    for (i = 0; i < 64; i++) source[i] = 0xff000000u | (DWORD)(i * 31 + 10);
    for (i = 0; i < 64 * 4; i++) canvas[i] = 0xff000000u;
    GdipCreateBitmapFromScan0(down ? 1 : 8, down ? 8 : 1, down ? 4 : 32, 0x26200a, (PIXEL_BYTE *)source, &from);
    GdipCreateBitmapFromScan0(down ? 4 : 64, down ? 64 : 4, down ? 16 : 256, 0x26200a, (PIXEL_BYTE *)canvas, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipSetInterpolationMode(g, mode);
    if (down) status = GdipDrawImageRectRectI(g, from, 0, dx, 1, dw, 0, sx, 1, sw, 2, 0, 0, 0);
    else status = GdipDrawImageRectRectI(g, from, dx, 0, dw, 1, sx, 0, sw, 1, 2, 0, 0, 0);
    say_hex((DWORD)(mode << 8 | down)); say(" "); say_hex((DWORD)sx); say(" "); say_hex((DWORD)sw); say(" "); say_hex((DWORD)dx); say(" "); say_hex((DWORD)dw); say(" "); say_status(status);
    for (i = 0; i < 20; i++) { say(" "); say_hex(canvas[down ? i * 4 : i] & 255); }
    end_line();
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
    GdipDisposeImage(from);
}

// 色の行列を掛けた 16 画素の絵を、大きさのまま透明な絵に描く。
static void matrix(int which, int enable, int type, int flags) {
    static const DWORD PIXELS[16] = {0xff000000, 0xffffffff, 0xffff0000, 0xff00ff00, 0xff0000ff, 0xff804020, 0x80804020, 0x80ffffff,
                                     0x40102030, 0x01ff8040, 0x00804020, 0xfe7f3f1f, 0xc0c86432, 0x7f010203, 0xff7f8081, 0x33cc9966};
    // 行は入力の R G B A と 1、列は出力の R G B A。値は float のビット。
    static const DWORD MATRICES[8][25] = {
        {0x3f800000,0,0,0,0, 0,0x3f800000,0,0,0, 0,0,0x3f800000,0,0, 0,0,0,0x3f800000,0, 0,0,0,0,0x3f800000},
        {0x3f800000,0,0,0,0, 0,0x3f800000,0,0,0, 0,0,0x3f800000,0,0, 0,0,0,0x3f000000,0, 0,0,0,0,0x3f800000},
        {0,0,0x3f800000,0,0, 0,0x3f800000,0,0,0, 0x3f800000,0,0,0,0, 0,0,0,0x3f800000,0, 0,0,0,0,0x3f800000},
        {0xbf800000,0,0,0,0, 0,0xbf800000,0,0,0, 0,0,0xbf800000,0,0, 0,0,0,0x3f800000,0, 0x3f800000,0x3f800000,0x3f800000,0,0x3f800000},
        {0x3e99999a,0x3e99999a,0x3e99999a,0,0, 0x3f170a3d,0x3f170a3d,0x3f170a3d,0,0, 0x3de147ae,0x3de147ae,0x3de147ae,0,0, 0,0,0,0x3f800000,0, 0,0,0,0,0x3f800000},
        {0x40000000,0,0,0,0, 0,0x3fc00000,0,0,0, 0,0,0x3eaaaaab,0,0, 0,0,0,0x3fc00000,0, 0x3dcccccd,0xbdcccccd,0x3e800000,0,0x3f800000},
        {0x3f800000,0,0,0x3e800000,0, 0,0x3f800000,0,0,0, 0,0,0x3f800000,0,0, 0x3e800000,0,0,0x3f800000,0, 0,0,0,0x3f000000,0x3f800000},
        {0x3f34b4b5,0x3c23d70a,0,0,0, 0x3b800000,0x3f7fbe77,0,0,0, 0,0,0x3f000000,0,0, 0,0,0,0x3f7ae148,0, 0x3b808081,0x3c008081,0x3f008081,0x3b808081,0x3f800000},
    };
    GPOBJ from = 0, image = 0, g = 0, attributes = 0;
    int i; DWORD status, set;
    for (i = 0; i < 16; i++) { source[i] = PIXELS[i]; canvas[i] = 0; }
    GdipCreateBitmapFromScan0(16, 1, 64, 0x26200a, (PIXEL_BYTE *)source, &from);
    GdipCreateBitmapFromScan0(16, 1, 64, 0x26200a, (PIXEL_BYTE *)canvas, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreateImageAttributes(&attributes);
    set = GdipSetImageAttributesColorMatrix(attributes, type, enable, MATRICES[which], 0, flags);
    status = GdipDrawImageRectRectI(g, from, 0, 0, 16, 1, 0, 0, 16, 1, 2, attributes, 0, 0);
    say("m "); say_hex((DWORD)(which << 12 | enable << 8 | type << 4 | flags)); say(" "); say_status(set); say(" "); say_status(status);
    for (i = 0; i < 16; i++) { say(" "); say_hex(canvas[i]); }
    end_line();
    GdipDisposeImageAttributes(attributes);
    GdipDeleteGraphics(g);
    GdipDisposeImage(image);
    GdipDisposeImage(from);
}

void entry(void) {
    DWORD token; int m, a, b, c, d, w;
    static const int SX[7] = {0, 1, 2, 5, -2, 6, 3};
    static const int SW[5] = {2, 3, 4, 8, 10};
    static const int DW[4] = {3, 4, 12, 13};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (m = 3; m <= 5; m += 2)
        for (a = 0; a < 7; a++) for (b = 0; b < 5; b++) for (c = 0; c < 4; c++)
            for (d = 0; d < 2; d++) one(m, SX[a], SW[b], d * 3, DW[c], 0);
    for (m = 3; m <= 5; m += 2)
        for (a = 0; a < 7; a++) for (c = 0; c < 4; c++) one(m, SX[a], 4, 1, DW[c], 1);
    for (w = 0; w < 8; w++) matrix(w, 1, 0, 0);
    matrix(1, 0, 0, 0); matrix(3, 1, 1, 0); matrix(3, 1, 2, 0); matrix(3, 1, 0, 1);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
