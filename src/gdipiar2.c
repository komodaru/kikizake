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
static DWORD src[256], dst[256];
static void status(DWORD s) { say(" "); say_dec(s); }
static void draw(GPOBJ image, int n, GPOBJ a, const char *name) {
    GPOBJ bmp = 0, g = 0;
    int i;
    DWORD c, s;
    GdipCreateBitmapFromScan0(n, 1, 0, 0x26200a, 0, &bmp);
    GdipGetImageGraphicsContext(bmp, &g);
    GdipSetCompositingMode(g, 1);
    s = GdipDrawImageRectRectI(g, image, 0, 0, n, 1, 0, 0, n, 1, 2, a, 0, 0);
    say(name); status(s);
    for (i = 0; i < n; i++) { GdipBitmapGetPixel(bmp, i, 0, &c); say(" "); say_hex(c); }
    end_line();
    GdipDeleteGraphics(g);
    GdipDisposeImage(bmp);
}
static const DWORD dup[] = {0xff000000, 0xff111111, 0xff000000, 0xff222222, 0xff111111, 0xff333333};
static const DWORD one[] = {0xff000000, 0xff111111};
static const DWORD two[] = {0xffffffff, 0xff222222};
static DWORD small[4] = {0xff000000, 0xffffffff, 0x00000000, 0xff111111};
void entry(void) {
    DWORD token = gp_start(), m[25];
    GPOBJ image = 0, grad = 0, a = 0;
    int i, k;
    static const float gammas[] = {0.3f, 0.45f, 1.8f, 2.2f};
    static const float limits[] = {0.1f, 0.33f, 0.501f, 0.7f, 0.9f, 0.999f, 0.001f};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 256; i++) src[i] = 0xff000000u | (DWORD)i * 0x010101u;
    GdipCreateBitmapFromScan0(256, 1, 1024, 0x26200a, src, &grad);
    GdipCreateBitmapFromScan0(4, 1, 16, 0x26200a, small, &image);
    GdipCreateImageAttributes(&a);
    for (k = 0; k < 4; k++) { GdipSetImageAttributesGamma(a, 1, 1, bits(gammas[k])); draw(grad, 256, a, "gamma"); }
    GdipResetImageAttributes(a, 1);
    for (k = 0; k < 7; k++) { GdipSetImageAttributesThreshold(a, 1, 1, bits(limits[k])); draw(grad, 256, a, "threshold"); }
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesRemapTable(a, 1, 1, 3, dup); draw(image, 4, a, "dup");
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesRemapTable(a, 0, 1, 1, one); draw(image, 4, a, "default");
    status(GdipSetImageAttributesToIdentity(a, 1)); draw(image, 4, a, "identity over default");
    status(GdipResetImageAttributes(a, 1)); draw(image, 4, a, "reset back to default");
    GdipSetImageAttributesRemapTable(a, 1, 1, 1, two); draw(image, 4, a, "bitmap");
    status(GdipSetImageAttributesRemapTable(a, 1, 0, 0, 0)); draw(image, 4, a, "bitmap disabled");
    status(GdipResetImageAttributes(a, 0)); draw(image, 4, a, "default reset");
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesColorKeys(a, 1, 1, 0xff111111, 0xff111111); GdipSetImageAttributesNoOp(a, 1, 1); draw(image, 4, a, "noop key");
    GdipSetImageAttributesNoOp(a, 1, 0); draw(image, 4, a, "noop key off");
    GdipResetImageAttributes(a, 1);
    GdipSetImageAttributesNoOp(a, 1, 1); GdipSetImageAttributesRemapTable(a, 0, 1, 1, one); draw(image, 4, a, "noop alone over default");
    GdipResetImageAttributes(a, 1); GdipSetImageAttributesToIdentity(a, 1); draw(image, 4, a, "identity alone over default");
    for (i = 0; i < 25; i++) m[i] = 0;
    m[0] = m[6] = m[12] = m[18] = m[24] = bits(1); m[20] = bits(0.5f);
    GdipResetImageAttributes(a, 1); GdipSetImageAttributesRemapTable(a, 1, 1, 1, one); GdipSetImageAttributesColorMatrix(a, 1, 1, m, 0, 0); draw(image, 4, a, "remap then matrix");
    GdipSetImageAttributesColorKeys(a, 1, 1, 0xff111111, 0xff111111); draw(image, 4, a, "remap key matrix");
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
