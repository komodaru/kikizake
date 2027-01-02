/* 色の差し替え表・ガンマ・しきい値などの画像属性を通した絵の画素を書く。 */
#include "gdiplus.h"
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ i);
IMPORT DWORD WINAPI GdipCreateImageAttributes(GPOBJ *made);
IMPORT DWORD WINAPI GdipDisposeImageAttributes(GPOBJ a);
IMPORT DWORD WINAPI GdipSetImageAttributesRemapTable(GPOBJ a, int type, int enable, int n, const DWORD *map);
IMPORT DWORD WINAPI GdipSetImageAttributesGamma(GPOBJ a, int type, int enable, REAL gamma);
IMPORT DWORD WINAPI GdipSetImageAttributesThreshold(GPOBJ a, int type, int enable, REAL t);
IMPORT DWORD WINAPI GdipSetImageAttributesNoOp(GPOBJ a, int type, int enable);
IMPORT DWORD WINAPI GdipSetImageAttributesToIdentity(GPOBJ a, int type);
IMPORT DWORD WINAPI GdipResetImageAttributes(GPOBJ a, int type);
IMPORT DWORD WINAPI GdipSetImageAttributesColorMatrix(GPOBJ a, int type, int enable, const DWORD *m, const DWORD *gray, int flags);
IMPORT DWORD WINAPI GdipSetImageAttributesColorKeys(GPOBJ a, int type, int enable, DWORD low, DWORD high);
IMPORT DWORD WINAPI GdipDrawImageRectRectI(GPOBJ g, GPOBJ image, int dx, int dy, int dw, int dh, int sx, int sy, int sw, int sh, int unit, GPOBJ attr, void *abort, void *data);
IMPORT DWORD WINAPI GdipSetCompositingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipBitmapGetPixel(GPOBJ bitmap, int x, int y, DWORD *color);
IMPORT DWORD WINAPI GdipGraphicsClear(GPOBJ g, DWORD color);
int _fltused = 1;
static DWORD bits(float f) { union { float f; DWORD d; } u; u.f = f; return u.d; }
static DWORD src[16] = {0xff000000, 0xffffffff, 0xffff0000, 0xff00ff00, 0xff0000ff, 0xff808080, 0xff404040, 0xffc0c0c0, 0x80ff0000, 0x00123456, 0xff123456, 0xff7f7f7f, 0xff010203, 0xfffefdfc, 0x40808080, 0xff3c9664};
static void status(DWORD s) { say(" "); say_dec(s); }
static void draw(GPOBJ image, GPOBJ a, const char *name) {
    GPOBJ bmp = 0, g = 0;
    int i;
    DWORD c, s;
    GdipCreateBitmapFromScan0(16, 1, 0, 0x26200a, 0, &bmp);
    GdipGetImageGraphicsContext(bmp, &g);
    GdipSetCompositingMode(g, 1);
    s = GdipDrawImageRectRectI(g, image, 0, 0, 16, 1, 0, 0, 16, 1, 2, a, 0, 0);
    say(name); status(s);
    for (i = 0; i < 16; i++) { GdipBitmapGetPixel(bmp, i, 0, &c); say(" "); say_hex(c); }
    end_line();
    GdipDeleteGraphics(g);
    GdipDisposeImage(bmp);
}
static void small_draw(GPOBJ image, GPOBJ a, const char *name) {
    GPOBJ bmp = 0, g = 0;
    int i;
    DWORD c, s;
    GdipCreateBitmapFromScan0(4, 1, 0, 0x26200a, 0, &bmp);
    GdipGetImageGraphicsContext(bmp, &g);
    GdipSetCompositingMode(g, 1);
    s = GdipDrawImageRectRectI(g, image, 0, 0, 4, 1, 0, 0, 4, 1, 2, a, 0, 0);
    say(name); status(s);
    for (i = 0; i < 4; i++) { GdipBitmapGetPixel(bmp, i, 0, &c); say(" "); say_hex(c); }
    end_line();
    GdipDeleteGraphics(g);
    GdipDisposeImage(bmp);
}
static void wide_draw(GPOBJ image, GPOBJ a, const char *name) {
    GPOBJ bmp = 0, g = 0;
    int i;
    DWORD c, s;
    GdipCreateBitmapFromScan0(256, 1, 0, 0x26200a, 0, &bmp);
    GdipGetImageGraphicsContext(bmp, &g);
    GdipSetCompositingMode(g, 1);
    s = GdipDrawImageRectRectI(g, image, 0, 0, 256, 1, 0, 0, 256, 1, 2, a, 0, 0);
    say(name); status(s);
    for (i = 0; i < 256; i++) { GdipBitmapGetPixel(bmp, i, 0, &c); say(" "); say_hex(c); }
    end_line();
    GdipDeleteGraphics(g);
    GdipDisposeImage(bmp);
}
static const DWORD dup[] = {0xff000000, 0xff111111, 0xff000000, 0xff222222, 0xff111111, 0xff333333};
static const DWORD one[] = {0xff000000, 0xff111111};
static const DWORD two[] = {0xffffffff, 0xff222222};
static DWORD small[4] = {0xff000000, 0xffffffff, 0x00000000, 0xff111111};
static DWORD ramp[256];
static const DWORD remap[] = {0xffff0000, 0xff0000ff, 0xff808080, 0x80102030, 0x00123456, 0xffabcdef, 0xffffffff, 0xff000000, 0xff0000ff, 0xffff0000};
void entry(void) {
    DWORD token = gp_start(), matrix[25];
    GPOBJ image = 0, a = 0, grad = 0, quad = 0;
    int i, k;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(16, 1, 64, 0x26200a, src, &image);
    draw(image, 0, "plain");
    for (i = 0; i < 25; i++) matrix[i] = 0;
    matrix[0] = matrix[6] = matrix[12] = matrix[18] = matrix[24] = bits(1); matrix[20] = bits(0.25f);
    GdipCreateImageAttributes(&a);
    status(GdipSetImageAttributesRemapTable(a, 1, 1, 5, remap)); draw(image, a, "remap");
    GdipSetImageAttributesColorMatrix(a, 1, 1, matrix, 0, 0); draw(image, a, "remap+matrix");
    GdipResetImageAttributes(a, 1); draw(image, a, "reset");
    status(GdipSetImageAttributesRemapTable(a, 1, 1, 0, remap)); status(GdipSetImageAttributesRemapTable(a, 1, 1, 1, 0)); status(GdipSetImageAttributesRemapTable(a, 1, 0, 0, 0)); status(GdipSetImageAttributesRemapTable(0, 1, 1, 1, remap)); status(GdipSetImageAttributesRemapTable(a, 5, 1, 1, remap)); end_line();
    GdipSetImageAttributesColorKeys(a, 1, 1, 0xff808080, 0xff808080); GdipSetImageAttributesRemapTable(a, 1, 1, 5, remap); draw(image, a, "key+remap");
    GdipResetImageAttributes(a, 1);
    {
        static const float gammas[] = {1.0f, 0.5f, 2.0f, 2.2f, 0.1f, 5.0f};
        for (k = 0; k < 6; k++) { status(GdipSetImageAttributesGamma(a, 1, 1, bits(gammas[k]))); draw(image, a, "gamma"); }
        status(GdipSetImageAttributesGamma(a, 1, 1, bits(0))); status(GdipSetImageAttributesGamma(a, 1, 1, bits(-1))); status(GdipSetImageAttributesGamma(a, 1, 0, bits(0))); end_line();
    }
    GdipResetImageAttributes(a, 1);
    {
        static const float t[] = {0.0f, 0.25f, 0.5f, 0.75f, 1.0f};
        for (k = 0; k < 5; k++) { status(GdipSetImageAttributesThreshold(a, 1, 1, bits(t[k]))); draw(image, a, "threshold"); }
    }
    GdipSetImageAttributesThreshold(a, 1, 1, bits(0.5f)); GdipSetImageAttributesGamma(a, 1, 1, bits(2.2f)); draw(image, a, "gamma+threshold");
    GdipSetImageAttributesColorMatrix(a, 1, 1, matrix, 0, 0); draw(image, a, "matrix+gamma+threshold");
    GdipSetImageAttributesThreshold(a, 1, 0, 0); draw(image, a, "matrix+gamma");
    GdipSetImageAttributesRemapTable(a, 1, 1, 5, remap); draw(image, a, "remap+matrix+gamma");
    status(GdipSetImageAttributesNoOp(a, 1, 1)); draw(image, a, "noop");
    status(GdipSetImageAttributesNoOp(a, 1, 0)); draw(image, a, "noop off");
    status(GdipSetImageAttributesToIdentity(a, 1)); draw(image, a, "identity");
    GdipSetImageAttributesColorMatrix(a, 1, 1, matrix, 0, 0); status(GdipSetImageAttributesToIdentity(a, 1)); draw(image, a, "identity2");
    status(GdipResetImageAttributes(a, 1));
    GdipSetImageAttributesRemapTable(a, 0, 1, 5, remap); draw(image, a, "default remap");
    GdipSetImageAttributesGamma(a, 1, 1, bits(2.0f)); draw(image, a, "default remap + bitmap gamma");
    status(GdipResetImageAttributes(a, 5)); status(GdipResetImageAttributes(0, 1)); status(GdipSetImageAttributesNoOp(0, 1, 1)); end_line();
    {
        DWORD m[25];
        static const float gammas[] = {0.3f, 2.2f};
        static const float limits[] = {0.1f, 0.501f, 0.999f};
    GdipCreateBitmapFromScan0(256, 1, 1024, 0x26200a, ramp, &grad);
    GdipCreateBitmapFromScan0(4, 1, 16, 0x26200a, small, &quad);
        for (k = 0; k < 2; k++) { GdipSetImageAttributesGamma(a, 1, 1, bits(gammas[k])); wide_draw(grad, a, "gamma"); }
    GdipResetImageAttributes(a, 1);
    for (k = 0; k < 3; k++) { GdipSetImageAttributesThreshold(a, 1, 1, bits(limits[k])); wide_draw(grad, a, "threshold"); }
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesRemapTable(a, 1, 1, 3, dup); small_draw(quad, a, "dup");
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesRemapTable(a, 0, 1, 1, one); small_draw(quad, a, "default");
    status(GdipSetImageAttributesToIdentity(a, 1)); small_draw(quad, a, "identity over default");
    status(GdipResetImageAttributes(a, 1)); small_draw(quad, a, "reset back to default");
    GdipSetImageAttributesRemapTable(a, 1, 1, 1, two); small_draw(quad, a, "bitmap");
    status(GdipSetImageAttributesRemapTable(a, 1, 0, 0, 0)); small_draw(quad, a, "bitmap disabled");
    status(GdipResetImageAttributes(a, 0)); small_draw(quad, a, "default reset");
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesColorKeys(a, 1, 1, 0xff111111, 0xff111111); GdipSetImageAttributesNoOp(a, 1, 1); small_draw(quad, a, "noop key");
    GdipSetImageAttributesNoOp(a, 1, 0); small_draw(quad, a, "noop key off");
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesNoOp(a, 1, 1); GdipSetImageAttributesRemapTable(a, 0, 1, 1, one); small_draw(quad, a, "noop alone over default");
    GdipResetImageAttributes(a, 1); GdipSetImageAttributesToIdentity(a, 1); small_draw(quad, a, "identity alone over default");
    for (i = 0; i < 25; i++) m[i] = 0;
    m[0] = m[6] = m[12] = m[18] = m[24] = bits(1); m[20] = bits(0.5f);
    GdipResetImageAttributes(a, 1); GdipSetImageAttributesRemapTable(a, 1, 1, 1, one); GdipSetImageAttributesColorMatrix(a, 1, 1, m, 0, 0); small_draw(quad, a, "remap then matrix");
    GdipSetImageAttributesColorKeys(a, 1, 1, 0xff111111, 0xff111111); small_draw(quad, a, "remap key matrix");
    GdipResetImageAttributes(a, 1); GdipSetImageAttributesRemapTable(a, 0, 1, 1, one);
    status(GdipSetImageAttributesNoOp(a, 1, 0)); small_draw(quad, a, "noop off alone over default");
    status(GdipSetImageAttributesRemapTable(a, 1, 0, 0, 0)); small_draw(quad, a, "remap off alone over default");
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
