/*
 * 整数でない位置と大きさの GdipDrawImageRect で描いた画素を出す。
 */
#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageRectRectI(GPOBJ g, GPOBJ image, int dx, int dy, int dw, int dh, int sx, int sy, int sw, int sh, int unit, GPOBJ attributes, void *callback, void *data);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipDrawImageRect(GPOBJ g, GPOBJ image, DWORD x, DWORD y, DWORD w, DWORD h);
IMPORT DWORD WINAPI GdipCreateImageAttributes(GPOBJ *made);
IMPORT DWORD WINAPI GdipDisposeImageAttributes(GPOBJ attributes);
IMPORT DWORD WINAPI GdipSetImageAttributesWrapMode(GPOBJ attributes, int wrap, DWORD color, int clamp);
static DWORD source[64 * 16], canvas[48 * 40];
void entry(void) {
    static const int MODES[2] = {5, 3};
    /* x, y, 幅, 高さ (単精度のビット列) */
    static const DWORD RECTS[32][4] = {
        {0x40200000u, 0x40400000u, 0x41c00000u, 0x41800000u},
        {0x40000000u, 0x40600000u, 0x41c00000u, 0x41800000u},
        {0x40100000u, 0x40700000u, 0x41c00000u, 0x41800000u},
        {0x40400000u, 0x40000000u, 0x41c40000u, 0x41800000u},
        {0x40400000u, 0x40000000u, 0x41c00000u, 0x41840000u},
        {0x40200000u, 0x40200000u, 0x42200000u, 0x41f00000u},
        {0x40400000u, 0x40000000u, 0x42153333u, 0x41ad999au},
        {0x3f8ccccdu, 0x409ccccdu, 0x41280000u, 0x40f00000u},
        {0x40400000u, 0x40000000u, 0x4119999au, 0x40cccccdu},
        {0x40b66666u, 0x3fa66666u, 0x41f1999au, 0x41cf3333u},
        {0x40000000u, 0x40000000u, 0x41400000u, 0x41000000u},
        {0x3f000000u, 0x3f000000u, 0x41c00000u, 0x41800000u},
        {0x40266666u, 0x404ccccdu, 0x40b147aeu, 0x40b147aeu},
        {0x3eed9168u, 0x3fd9999au, 0x41900000u, 0x41180000u},
        {0x40595810u, 0x3f800000u, 0x41c88f5cu, 0x41e4b852u},
        {0x40966666u, 0x40f9999au, 0x41b00000u, 0x41300000u},
        {0x408a6666u, 0x401df3b6u, 0x411547aeu, 0x41900000u},
        {0x403ea7f0u, 0x40b64dd3u, 0x40a00000u, 0x41833333u},
        {0x405ae148u, 0x406e147bu, 0x41800000u, 0x41c3999au},
        {0x40c66666u, 0x40930a3du, 0x41a26666u, 0x41b5999au},
        {0x409ccccdu, 0x3f70a3d7u, 0x410ccccdu, 0x40e33333u},
        {0x4057ef9eu, 0x3f1ef9dbu, 0x41b8cccdu, 0x41433333u},
        {0x409828f6u, 0x40cccccdu, 0x4201999au, 0x417ccccdu},
        {0x3f051eb8u, 0x40b39581u, 0x41b9d70au, 0x41c9999au},
        {0x40b774bcu, 0x4031eb85u, 0x41770a3du, 0x40c00000u},
        {0x3fe00000u, 0x3f800000u, 0x41873333u, 0x40a66666u},
        {0x404d70a4u, 0x40e23d71u, 0x4204cccdu, 0x41b0cccdu},
        {0x40aeb852u, 0x40f66666u, 0x40c00000u, 0x41100000u},
        {0x3dc6a7f0u, 0x3fbae148u, 0x40466666u, 0x418b70a4u},
        {0x40900000u, 0x40b0c49cu, 0x42110a3du, 0x41a80000u},
        {0x4069cac1u, 0x40cc28f6u, 0x41873333u, 0x40b9999au},
        {0x404ccccdu, 0x3f000000u, 0x41900000u, 0x41400000u}};
    DWORD token; int m, z, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    SetLastError(MARK);
    for (i = 0; i < 64 * 16; i++) {
        DWORD v = (DWORD)i * 2654435761u + 0x12345678u;
        source[i] = 0xff000000u | (v >> 8);
        if (i % 7 == 3) source[i] &= 0x80ffffffu;
    }
    for (m = 0; m < 2; m++) for (z = 0; z < 32; z++) {
        GPOBJ from = 0, image = 0, g = 0;
        DWORD st, sum = 2166136261u;
        for (i = 0; i < 48 * 40; i++) canvas[i] = 0;
        GdipCreateBitmapFromScan0(24, 16, 256, 0x26200a, (PIXEL_BYTE *)source, &from);
        GdipCreateBitmapFromScan0(48, 40, 192, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetInterpolationMode(g, MODES[m]);
        st = GdipDrawImageRect(g, from, RECTS[z][0], RECTS[z][1], RECTS[z][2], RECTS[z][3]);
        for (i = 0; i < 48 * 40; i++) sum = (sum ^ canvas[i]) * 16777619u;
        say("r "); say_hex((DWORD)(m << 8 | z)); say(" "); say_status(st); say(" "); say_hex(sum); end_line();
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        GdipDisposeImage(from);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
