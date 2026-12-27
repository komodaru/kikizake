/*
 * ファイルから読んだ絵を大きさを指定せずに描くときの画素を、解像度の値を変えて出す (BMP の 1 m の画素の数)。
 */
#include "gdiplus.h"
#include "gdipfam.h"
#include "wicfiles.h"
#include "gdipimages.h"
IMPORT DWORD WINAPI GdipCloneBitmapAreaI(int x, int y, int w, int h, int format, GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageHorizontalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageVerticalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageI(GPOBJ g, GPOBJ image, int x, int y);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipCreateBitmapFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipGetImageHorizontalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageVerticalResolution(GPOBJ image, DWORD *value);
IMPORT long WINAPI CreateStreamOnHGlobal(void *memory, DWORD delete_on_release, void **stream);
IMPORT void *WINAPI GlobalAlloc(unsigned flags, DWORD size);
IMPORT void *WINAPI GlobalLock(void *memory);
IMPORT BOOL WINAPI GlobalUnlock(void *memory);
static DWORD px[96 * 64];
static void p32(unsigned char *at, DWORD v) { at[0] = v; at[1] = v >> 8; at[2] = v >> 16; at[3] = v >> 24; }
static GPOBJ load(int w, int h, DWORD wppm, DWORD hppm) {
    DWORD size = 54 + (DWORD)(w * h) * 4;
    void *block = GlobalAlloc(2, size), *stream = 0;
    unsigned char *to = GlobalLock(block);
    GPOBJ image = 0;
    int i, x, y;
    for (i = 0; i < 54; i++) to[i] = 0;
    to[0] = 'B'; to[1] = 'M';
    p32(to + 2, size); p32(to + 10, 54); p32(to + 14, 40); p32(to + 18, (DWORD)w); p32(to + 22, (DWORD)h);
    to[26] = 1; to[28] = 32; p32(to + 38, wppm); p32(to + 42, hppm);
    for (y = 0; y < h; y++) for (x = 0; x < w; x++)
        p32(to + 54 + ((h - 1 - y) * w + x) * 4, 0x00010100u * (DWORD)((x * 53 + y * 97) & 255) | (DWORD)((x * 29 + y * 151) & 255));
    GlobalUnlock(block);
    CreateStreamOnHGlobal(block, 1, &stream);
    GdipCreateBitmapFromStream(stream, &image);
    return image;
}
static void res(const char *name, GPOBJ image) {
    DWORD x = 0, y = 0;
    GdipGetImageHorizontalResolution(image, &x);
    GdipGetImageVerticalResolution(image, &y);
    say(name); say(" "); say_hex(x); say(" "); say_hex(y); end_line();
}
static void one(const char *name, const unsigned char *data, DWORD size) {
    void *block = GlobalAlloc(2, size), *stream = 0;
    unsigned char *to = GlobalLock(block);
    GPOBJ image = 0;
    DWORD i;
    for (i = 0; i < size; i++) to[i] = data[i];
    GlobalUnlock(block);
    CreateStreamOnHGlobal(block, 1, &stream);
    if (GdipCreateBitmapFromStream(stream, &image) == 0) res(name, image);
}
void entry(void) {
    DWORD token, k, at = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (k = 0; k < sizeof files / sizeof files[0]; k++) { one(files[k].name, small + at, files[k].size); at += files[k].size; }
    at = 0;
    for (k = 0; k < sizeof extras / sizeof extras[0]; k++) { one(extras[k].name, more + at, extras[k].size); at += extras[k].size; }
    {
        GPOBJ image = load(8, 8, 2835, 2835), part = 0;
        res("bmp2835", image);
        GdipCloneBitmapAreaI(1, 1, 4, 4, 0x22009, image, &part);
        res("area", part);
        part = 0;
        GdipCloneBitmapAreaI(0, 0, 8, 8, 0x26200a, image, &part);
        res("whole", part);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
