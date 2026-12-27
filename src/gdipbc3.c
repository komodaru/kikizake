#include "gdiplus.h"
#include "gdipfam.h"
#include "gdipbmp.h"
// 回転・傾き・裏返しの変換の下の GdipDrawImage の系統。補間、合成の仕方、回転の角度、傾き、移動、拡大、描く先、切り抜きを
// 変えて描き、絵の全画素のハッシュと、一行と一列を出す。元の絵は半透明の画素を持つ。
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageRectI(GPOBJ g, GPOBJ image, int x, int y, int w, int h);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetCompositingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetClipRectI(GPOBJ g, int x, int y, int w, int h, int combine);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, DWORD dx, DWORD dy, int order);
IMPORT DWORD WINAPI GdipRotateWorldTransform(GPOBJ g, DWORD angle, int order);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, DWORD sx, DWORD sy, int order);
IMPORT DWORD WINAPI GdipCreateMatrix2(DWORD a, DWORD b, DWORD c, DWORD d, DWORD x, DWORD y, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);
IMPORT DWORD WINAPI GdipMultiplyWorldTransform(GPOBJ g, GPOBJ m, int order);

static DWORD source[16 * 4], canvas[64];
static const DWORD CASES[24][3] = {
    {0, 255, (DWORD)-320},
    {0, 255, (DWORD)-384},
    {0, 255, (DWORD)-448},
    {0, 255, (DWORD)-512},
    {128, 255, (DWORD)-320},
    {128, 255, (DWORD)-384},
    {128, 255, (DWORD)-448},
    {128, 255, (DWORD)-512},
    {128, 0, (DWORD)-320},
    {128, 0, (DWORD)-384},
    {128, 0, (DWORD)-448},
    {128, 0, (DWORD)-512},
    {255, 0, (DWORD)-320},
    {255, 0, (DWORD)-384},
    {255, 0, (DWORD)-448},
    {255, 0, (DWORD)-512},
    {0, 128, (DWORD)-320},
    {0, 128, (DWORD)-384},
    {0, 128, (DWORD)-448},
    {0, 128, (DWORD)-512},
    {40, 201, (DWORD)-320},
    {40, 201, (DWORD)-384},
    {40, 201, (DWORD)-448},
    {40, 201, (DWORD)-512},
};
void entry(void) {
    DWORD token; int c, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (c = 0; c < 24; c++) {
        const DWORD *k = CASES[c];
        GPOBJ from = 0, image = 0, g = 0; DWORD status;
        for (i = 0; i < 64; i++) source[i] = 0xff000000u | ((i % 16) == 7 ? k[1] : k[0]) * 0x010101u;
        for (i = 0; i < 64; i++) canvas[i] = 0xff000000u;
        GdipCreateBitmapFromScan0(16, 4, 64, 0x26200a, (PIXEL_BYTE *)source, &from);
        GdipCreateBitmapFromScan0(64, 1, 256, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetInterpolationMode(g, 4);
        GdipSetCompositingMode(g, 1);
        status = GdipDrawImageRectI(g, from, (int)k[2], 0, 1024, 4);
        say_hex((DWORD)c); say(" "); say_status(status);
        say(" |"); for (i = 0; i < 64; i++) { say(" "); say_hex(canvas[i]); }
        end_line();
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        GdipDisposeImage(from);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
