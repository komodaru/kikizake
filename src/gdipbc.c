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

static DWORD source[16 * 4], canvas[64 * 8];
static const DWORD CASES[54][3] = {
    {4, 16, 7},
    {4, 16, 0},
    {4, 32, 7},
    {4, 32, 0},
    {4, 64, 7},
    {4, 64, 0},
    {4, 24, 7},
    {4, 24, 0},
    {4, 17, 7},
    {4, 17, 0},
    {4, 40, 7},
    {4, 40, 0},
    {4, 8, 7},
    {4, 8, 0},
    {4, 12, 7},
    {4, 12, 0},
    {4, 5, 7},
    {4, 5, 0},
    {6, 16, 7},
    {6, 16, 0},
    {6, 32, 7},
    {6, 32, 0},
    {6, 64, 7},
    {6, 64, 0},
    {6, 24, 7},
    {6, 24, 0},
    {6, 17, 7},
    {6, 17, 0},
    {6, 40, 7},
    {6, 40, 0},
    {6, 8, 7},
    {6, 8, 0},
    {6, 12, 7},
    {6, 12, 0},
    {6, 5, 7},
    {6, 5, 0},
    {7, 16, 7},
    {7, 16, 0},
    {7, 32, 7},
    {7, 32, 0},
    {7, 64, 7},
    {7, 64, 0},
    {7, 24, 7},
    {7, 24, 0},
    {7, 17, 7},
    {7, 17, 0},
    {7, 40, 7},
    {7, 40, 0},
    {7, 8, 7},
    {7, 8, 0},
    {7, 12, 7},
    {7, 12, 0},
    {7, 5, 7},
    {7, 5, 0},
};
void entry(void) {
    DWORD token; int c, i, j;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (c = 0; c < 54; c++) {
        const DWORD *k = CASES[c];
        GPOBJ from = 0, image = 0, g = 0; DWORD status;
        for (i = 0; i < 64; i++) source[i] = (i % 16) == (int)k[2] ? 0xffffffffu : 0xff000000u;
        for (i = 0; i < 512; i++) canvas[i] = 0xff000000u;
        GdipCreateBitmapFromScan0(16, 4, 64, 0x26200a, (PIXEL_BYTE *)source, &from);
        GdipCreateBitmapFromScan0(64, 8, 256, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetInterpolationMode(g, (int)k[0]);
        GdipSetCompositingMode(g, 1);
        status = GdipDrawImageRectI(g, from, 0, 0, (int)k[1], 4);
        say_hex((DWORD)c); say(" "); say_status(status);
        for (j = 0; j < 5; j++) { say(" |"); for (i = 0; i < 64; i++) { say(" "); say_hex(canvas[j * 64 + i]); } }
        end_line();
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        GdipDisposeImage(from);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
