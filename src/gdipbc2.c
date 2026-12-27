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

static DWORD source[35], canvas[24 * 24];
static const DWORD PIX[2][35] = {{0xfff7aa43u, 0xff4ff61eu, 0xffcd56adu, 0xff4c74a4u, 0xff533e20u, 0xff3114a8u, 0xfffef465u, 0xfff78d79u, 0xffe2d7e9u, 0xff5f49f2u, 0xff45c71eu, 0xff88e310u, 0xff65fae6u, 0xff4b0948u, 0xffa133b1u, 0xff76f0b4u, 0xff977b70u, 0xffd38f0au, 0xff88caf7u, 0xff6f69e8u, 0xff9d4ce6u, 0xff0bd702u, 0xff894391u, 0xfff57fa9u, 0xffc3f7d2u, 0xff66b837u, 0xff5830dbu, 0xffb88f92u, 0xff7a4750u, 0xffa4e2b5u, 0xfff716c6u, 0xff498744u, 0xffd63abeu, 0xfff58ccdu, 0xff6958fdu},
{0x8e9f7f9du, 0xb88062f1u, 0xf5d38680u, 0xace3ca83u, 0xf56e5393u, 0xda97fa80u, 0x42351e6eu, 0xdbcceb43u, 0x41483337u, 0xdd771fceu, 0x503c14afu, 0x6c5d1484u, 0x15ff355bu, 0x17b76878u, 0x4ab1016cu, 0x5b4e241du, 0xacee0cfbu, 0x1c32149u, 0x55b59469u, 0x6fac33a8u, 0x7c63fa29u, 0xf490fc43u, 0x64135548u, 0x8b5af321u, 0x4656c0cbu, 0xaa59d208u, 0x1cceb371u, 0xe8a4a067u, 0xc5bd4486u, 0xc1dff107u, 0x43fdd202u, 0xf6197c0eu, 0x5a270308u, 0xb7d4f68fu, 0xa181a49du},
};
static const DWORD CASES[120][7] = {
    {4, 9, 5, 2, (DWORD)-1, 0, 0},
    {4, 13, 5, 1, 3, 1, 1},
    {4, 20, 5, 2, (DWORD)-2, 1, 0},
    {4, 17, 5, 2, (DWORD)-1, 0, 1},
    {4, 8, 5, 2, 2, 1, 0},
    {4, 17, 5, 3, (DWORD)-1, 1, 1},
    {4, 9, 5, 2, 1, 0, 0},
    {4, 2, 5, (DWORD)-1, 2, 1, 1},
    {4, 3, 5, (DWORD)-2, 0, 1, 0},
    {4, 17, 5, 3, 1, 0, 1},
    {4, 15, 5, 3, 2, 1, 0},
    {4, 16, 5, 0, (DWORD)-2, 1, 1},
    {4, 3, 5, 1, (DWORD)-1, 0, 0},
    {4, 10, 5, 3, 0, 1, 1},
    {4, 15, 5, 1, 2, 1, 0},
    {4, 13, 5, 2, 1, 0, 1},
    {4, 20, 5, 0, 3, 1, 0},
    {4, 2, 5, 2, 3, 1, 1},
    {4, 7, 5, 2, 2, 0, 0},
    {4, 20, 5, 3, 3, 1, 1},
    {4, 8, 5, 0, 0, 1, 0},
    {4, 5, 5, 1, 3, 0, 1},
    {4, 17, 5, 0, (DWORD)-2, 1, 0},
    {4, 15, 5, (DWORD)-2, 0, 1, 1},
    {4, 15, 5, (DWORD)-2, (DWORD)-2, 0, 0},
    {4, 21, 5, (DWORD)-2, 1, 1, 1},
    {4, 20, 5, 2, 0, 1, 0},
    {4, 18, 5, (DWORD)-2, 0, 0, 1},
    {4, 2, 5, (DWORD)-2, 2, 1, 0},
    {4, 19, 5, (DWORD)-1, 1, 1, 1},
    {4, 11, 21, 0, (DWORD)-1, 0, 0},
    {4, 3, 12, 0, 0, 1, 1},
    {4, 6, 14, 1, 1, 1, 0},
    {4, 18, 14, 3, 2, 0, 1},
    {4, 19, 5, 2, 2, 1, 0},
    {4, 10, 15, 3, 3, 1, 1},
    {4, 9, 11, 1, 0, 0, 0},
    {4, 18, 11, 2, 0, 1, 1},
    {4, 2, 15, 2, 0, 1, 0},
    {4, 2, 14, 2, 2, 0, 1},
    {4, 6, 3, 3, 3, 1, 0},
    {4, 12, 16, 0, 3, 1, 1},
    {4, 13, 21, 3, 0, 0, 0},
    {4, 17, 2, 2, (DWORD)-2, 1, 1},
    {4, 2, 13, 0, 3, 1, 0},
    {4, 16, 11, 2, 2, 0, 1},
    {4, 12, 7, 0, (DWORD)-1, 1, 0},
    {4, 12, 13, 2, 0, 1, 1},
    {4, 11, 14, (DWORD)-2, (DWORD)-2, 0, 0},
    {4, 20, 6, 0, 2, 1, 1},
    {4, 9, 10, (DWORD)-1, 0, 1, 0},
    {4, 7, 15, 3, 3, 0, 1},
    {4, 5, 5, 2, 0, 1, 0},
    {4, 12, 9, 1, (DWORD)-1, 1, 1},
    {4, 4, 12, 3, 3, 0, 0},
    {4, 8, 20, 1, 0, 1, 1},
    {4, 9, 5, (DWORD)-2, 2, 1, 0},
    {4, 8, 12, 2, (DWORD)-1, 0, 1},
    {4, 10, 12, 3, (DWORD)-2, 1, 0},
    {4, 21, 13, 2, (DWORD)-1, 1, 1},
    {4, 15, 11, 2, 0, 0, 0},
    {4, 16, 13, 3, 1, 1, 1},
    {4, 11, 15, 2, 1, 1, 0},
    {4, 3, 15, (DWORD)-1, (DWORD)-1, 0, 1},
    {4, 2, 17, 2, 2, 1, 0},
    {4, 15, 19, 3, (DWORD)-1, 1, 1},
    {4, 3, 16, 3, 3, 0, 0},
    {4, 18, 11, 2, 0, 1, 1},
    {4, 9, 4, 2, 0, 1, 0},
    {4, 5, 9, (DWORD)-2, (DWORD)-2, 0, 1},
    {4, 18, 8, 1, 2, 1, 0},
    {4, 3, 2, 1, 3, 1, 1},
    {4, 5, 7, 2, 0, 0, 0},
    {4, 9, 2, 2, 2, 1, 1},
    {4, 15, 3, 2, (DWORD)-2, 1, 0},
    {4, 12, 6, 0, 2, 0, 1},
    {4, 17, 3, 0, (DWORD)-1, 1, 0},
    {4, 8, 5, 2, (DWORD)-2, 1, 1},
    {4, 7, 9, 0, (DWORD)-1, 0, 0},
    {4, 2, 17, 3, 2, 1, 1},
    {4, 14, 3, 0, (DWORD)-1, 1, 0},
    {4, 10, 21, 2, 2, 0, 1},
    {4, 15, 3, 1, 0, 1, 0},
    {4, 2, 3, (DWORD)-1, (DWORD)-2, 1, 1},
    {4, 5, 3, (DWORD)-2, 1, 0, 0},
    {4, 3, 4, 2, 2, 1, 1},
    {4, 17, 12, (DWORD)-1, 0, 1, 0},
    {4, 4, 13, 1, 3, 0, 1},
    {4, 14, 20, 0, 0, 1, 0},
    {4, 10, 8, 0, 1, 1, 1},
    {4, 5, 6, 2, (DWORD)-2, 0, 0},
    {4, 14, 4, 2, (DWORD)-1, 1, 1},
    {4, 3, 13, 1, 2, 1, 0},
    {4, 19, 14, 3, (DWORD)-2, 0, 1},
    {4, 21, 15, (DWORD)-2, 0, 1, 0},
    {4, 17, 12, 1, 3, 1, 1},
    {4, 15, 16, (DWORD)-2, (DWORD)-1, 0, 0},
    {4, 8, 19, 0, 3, 1, 1},
    {4, 20, 4, 1, (DWORD)-1, 1, 0},
    {4, 15, 6, (DWORD)-2, 0, 0, 1},
    {4, 13, 19, 0, (DWORD)-2, 1, 0},
    {4, 16, 5, 3, 3, 1, 1},
    {4, 18, 14, 3, (DWORD)-2, 0, 0},
    {4, 12, 20, 2, (DWORD)-2, 1, 1},
    {4, 20, 2, 1, (DWORD)-1, 1, 0},
    {4, 9, 14, (DWORD)-2, 2, 0, 1},
    {4, 4, 20, (DWORD)-2, 3, 1, 0},
    {4, 14, 7, (DWORD)-2, 0, 1, 1},
    {4, 5, 2, (DWORD)-2, 3, 0, 0},
    {4, 17, 11, 2, 0, 1, 1},
    {4, 4, 3, 2, 2, 1, 0},
    {4, 18, 9, (DWORD)-2, 2, 0, 1},
    {4, 5, 19, (DWORD)-2, 2, 1, 0},
    {4, 12, 20, (DWORD)-1, (DWORD)-2, 1, 1},
    {4, 9, 7, 3, (DWORD)-1, 0, 0},
    {4, 16, 21, 3, 1, 1, 1},
    {4, 10, 13, 2, 1, 1, 0},
    {4, 13, 19, 1, (DWORD)-2, 0, 1},
    {4, 14, 18, (DWORD)-1, 1, 1, 0},
    {4, 7, 15, 3, 2, 1, 1},
};
void entry(void) {
    DWORD token; int c, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (c = 0; c < 120; c++) {
        const DWORD *k = CASES[c];
        GPOBJ from = 0, image = 0, g = 0; DWORD status;
        for (i = 0; i < 35; i++) source[i] = PIX[k[6]][i];
        for (i = 0; i < 576; i++) canvas[i] = 0xff000000u;
        GdipCreateBitmapFromScan0(7, 5, 28, 0x26200a, (PIXEL_BYTE *)source, &from);
        GdipCreateBitmapFromScan0(24, 24, 96, 0x26200a, (PIXEL_BYTE *)canvas, &image);
        GdipGetImageGraphicsContext(image, &g);
        GdipSetInterpolationMode(g, (int)k[0]);
        GdipSetCompositingMode(g, (int)k[5]);
        status = GdipDrawImageRectI(g, from, (int)k[3], (int)k[4], (int)k[1], (int)k[2]);
        say_hex((DWORD)c); say(" "); say_status(status);
        say(" |"); for (i = 0; i < 576; i++) { say(" "); say_hex(canvas[i]); }
        end_line();
        GdipDeleteGraphics(g);
        GdipDisposeImage(image);
        GdipDisposeImage(from);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
