/* GdipGetDC、GdipReleaseDC と GdipGetImageThumbnail の形。 */
#include "gdiplus.h"
#include "gdipbmp.h"
int _fltused;
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *g);
IMPORT DWORD WINAPI GdipGetDC(GPOBJ g, void **dc);
IMPORT DWORD WINAPI GdipReleaseDC(GPOBJ g, void *dc);
IMPORT DWORD WINAPI GdipGraphicsClear(GPOBJ g, DWORD color);
IMPORT DWORD WINAPI GdipCreateFromHDC(void *dc, GPOBJ *g);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, float x, float y, int order);
IMPORT DWORD WINAPI GdipSetClipRect(GPOBJ g, float x, float y, float w, float h, int mode);
IMPORT DWORD WINAPI GdipGetImageThumbnail(GPOBJ image, DWORD w, DWORD h, GPOBJ *thumb, void *callback, void *data);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *w);
IMPORT DWORD WINAPI GdipGetImageHeight(GPOBJ image, DWORD *h);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *f);
IMPORT void *WINAPI CreateCompatibleDC(void *dc);
IMPORT void *WINAPI CreateDIBSection(void *dc, const void *info, DWORD usage, void **bits, void *section, DWORD offset);
IMPORT void *WINAPI CreateCompatibleBitmap(void *dc, int w, int h);
IMPORT void *WINAPI CreateBitmap(int w, int h, DWORD planes, DWORD bits, const void *data);
IMPORT void *WINAPI SelectObject(void *dc, void *object);
IMPORT DWORD WINAPI GetPixel(void *dc, int x, int y);
IMPORT DWORD WINAPI SetPixel(void *dc, int x, int y, DWORD color);
IMPORT int WINAPI GetMapMode(void *dc);
IMPORT int WINAPI GetDeviceCaps(void *dc, int index);
IMPORT int WINAPI GetClipBox(void *dc, int *rect);
IMPORT int WINAPI GetViewportOrgEx(void *dc, int *point);
IMPORT DWORD WINAPI GetObjectType(void *object);
IMPORT void *WINAPI GetCurrentObject(void *dc, DWORD type);
IMPORT int WINAPI GetObjectW(void *object, int size, void *out_);

static void pixels(GPOBJ image, int n) {
    DWORD c = 0; int x;
    for (x = 0; x < n; x++) { GdipBitmapGetPixel(image, x, 0, &c); say_hex(c); say(" "); }
}

static void about_dc(void *dc) {
    int box[4] = {0, 0, 0, 0}, org[2] = {9, 9}; DWORD bm[8] = {0};
    void *bitmap = GetCurrentObject(dc, 7);
    say(" type "); say_dec(GetObjectType(dc)); say(" map "); say_dec(GetMapMode(dc));
    say(" bpp "); say_dec(GetDeviceCaps(dc, 12)); say(" res "); say_dec(GetDeviceCaps(dc, 8)); say(" "); say_dec(GetDeviceCaps(dc, 10));
    say(" clip "); say_dec(GetClipBox(dc, box)); say(" "); say_words((const DWORD *)box, 4);
    GetViewportOrgEx(dc, org); say(" org "); say_words((const DWORD *)org, 2);
    say(" bmp "); say_dec(GetObjectW(bitmap, 24, bm)); say(" "); say_words(bm, 6);
}

static void thumb(GPOBJ image, DWORD w, DWORD h) {
    GPOBJ made = 0; DWORD s, a = 0, b = 0, f = 0, c = 0; int x, y;
    SetLastError(MARK);
    s = GdipGetImageThumbnail(image, w, h, &made, 0, 0);
    say("t "); say_dec(w); say(" "); say_dec(h); say(" "); say_status(s);
    if (!s) {
        GdipGetImageWidth(made, &a); GdipGetImageHeight(made, &b); GdipGetImagePixelFormat(made, &f);
        say(" "); say_dec(a); say(" "); say_dec(b); say(" "); say_hex(f);
        if (a <= 16 && b <= 12) for (y = 0; y < (int)b; y++) for (x = 0; x < (int)a; x++) { GdipBitmapGetPixel(made, x, y, &c); say(" "); say_hex(c); }
        GdipDisposeImage(made);
    }
    end_line(); gp_flush();
}

void entry(void) {
    DWORD token = gp_start();
    GPOBJ image = 0, g = 0, h = 0, big = 0; void *dc = 0, *dc2 = 0, *screen, *mem, *bitmap; DWORD s; int x, y;
    out = GetStdHandle(STD_OUTPUT_HANDLE);

    /* image graphics */
    GdipCreateBitmapFromScan0(6, 4, 0, ARGB, 0, &image); GdipGetImageGraphicsContext(image, &g);
    GdipBitmapSetPixel(image, 0, 0, 0xff112233); GdipBitmapSetPixel(image, 1, 0, 0x80ff0000); GdipBitmapSetPixel(image, 2, 0, 0x00000000); GdipBitmapSetPixel(image, 3, 0, 0xffffffff);
    s = GdipGetDC(g, &dc); say("image "); say_status(s); about_dc(dc); end_line();
    say("read "); for (x = 0; x < 6; x++) { say_hex(GetPixel(dc, x, 0)); say(" "); } end_line(); gp_flush();
    SetLastError(MARK);
    say("busy "); say_status(GdipGetDC(g, &dc2)); say(" "); say_status(GdipGraphicsClear(g, 0)); say(" "); say_status(GdipReleaseDC(g, 0)); say(" "); say_status(GdipTranslateWorldTransform(g, 0, 0, 0)); end_line();
    SetPixel(dc, 4, 0, 0x00332211); SetPixel(dc, 1, 0, 0x0000ff00); SetPixel(dc, 5, 0, GetPixel(dc, 5, 0));
    say("held "); pixels(image, 6); end_line();
    say("release "); say_status(GdipReleaseDC(g, dc)); say(" "); pixels(image, 6); end_line();
    say("again "); say_status(GdipReleaseDC(g, dc)); say(" "); say_status(GdipGraphicsClear(g, 0xff000000)); end_line(); gp_flush();
    /* transform and clip */
    GdipTranslateWorldTransform(g, 2, 1, 0); GdipSetClipRect(g, 0, 0, 2, 2, 0);
    say("xform "); say_status(GdipGetDC(g, &dc)); about_dc(dc); SetPixel(dc, 0, 0, 0xff); SetPixel(dc, 2, 1, 0xff00); SetPixel(dc, 5, 3, 0xff0000); say_status(GdipReleaseDC(g, dc)); say(" ");
    for (y = 0; y < 4; y++) { DWORD c = 0; for (x = 0; x < 6; x++) { GdipBitmapGetPixel(image, x, y, &c); say_hex(c); say(" "); } }
    end_line(); gp_flush();

    /* HDC graphics */
    screen = CreateCompatibleDC(0);
    { DWORD info[11] = {40, 6, (DWORD)-4, 1 | (32 << 16), 0, 0, 0, 0, 0, 0, 0}; void *bits = 0;
      bitmap = CreateDIBSection(screen, info, 0, &bits, 0, 0); }
    mem = SelectObject(screen, bitmap);
    GdipCreateFromHDC(screen, &h);
    say("hdc "); say_status(GdipGetDC(h, &dc)); say(" same "); say_dec(dc == screen); about_dc(dc); end_line();
    GdipTranslateWorldTransform(h, 2, 1, 0);
    SetLastError(MARK);
    say("hbusy "); say_status(GdipGetDC(h, &dc2)); say(" "); say_status(GdipReleaseDC(h, 0)); say(" "); say_status(GdipReleaseDC(h, dc)); say(" "); say_status(GdipGetDC(h, &dc)); say(" same "); say_dec(dc == screen); about_dc(dc); say(" "); say_status(GdipReleaseDC(h, dc)); end_line(); gp_flush();

    SetLastError(MARK);
    say("null "); say_status(GdipGetDC(0, &dc)); say(" "); say_status(GdipGetDC(h, 0)); say(" "); say_status(GdipReleaseDC(0, dc)); say(" "); say_status(GdipReleaseDC(h, dc)); end_line();
    GdipDeleteGraphics(h); SelectObject(screen, mem);

    /* thumbnails */
    GdipCreateBitmapFromScan0(8, 6, 0, ARGB, 0, &big);
    for (y = 0; y < 6; y++) for (x = 0; x < 8; x++) GdipBitmapSetPixel(big, x, y, 0xff000000u | (x * 32) << 16 | (y * 40) << 8 | ((x + y) & 1) * 255);
    thumb(big, 5, 7); thumb(big, 13, 11); thumb(big, 4, 3); thumb(big, 0, 0); thumb(big, 4, 0); thumb(big, 0, 3); thumb(big, 1, 1); thumb(big, 8, 6); thumb(big, 3, 2); thumb(big, 16, 12); thumb(big, 200, 2);
    for (y = 0; y < 6; y++) for (x = 0; x < 8; x++) GdipBitmapSetPixel(big, x, y, (DWORD)(x * 36) << 24 | 0x80c040);
    thumb(big, 4, 3); thumb(big, 3, 5);
    { GPOBJ small = 0; GdipCreateBitmapFromScan0(5, 3, 0, RGB32, 0, &small); for (y = 0; y < 3; y++) for (x = 0; x < 5; x++) GdipBitmapSetPixel(small, x, y, 0xff000000u | (x * 50) << 16 | (y * 90) << 8); thumb(small, 7, 5); thumb(small, 2, 2); }
    SetLastError(MARK); say("tnull "); say_status(GdipGetImageThumbnail(0, 1, 1, &h, 0, 0)); say(" "); say_status(GdipGetImageThumbnail(big, 1, 1, 0, 0, 0)); end_line();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
