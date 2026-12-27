/*
 * ファイルから読んだ絵を大きさを指定せずに描くときの画素を、解像度の値を変えて出す (BMP の 1 m の画素の数)。
 */
#include "gdiplus.h"
#include "gdipfam.h"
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
static DWORD px[32 * 32];
static void p32(unsigned char *at, DWORD v) { at[0] = v; at[1] = v >> 8; at[2] = v >> 16; at[3] = v >> 24; }
static GPOBJ load(DWORD wppm, DWORD hppm) {
    void *block = GlobalAlloc(2, 54 + 35 * 4), *stream = 0;
    unsigned char *to = GlobalLock(block);
    GPOBJ image = 0;
    int i;
    for (i = 0; i < 54 + 35 * 4; i++) to[i] = 0;
    to[0] = 'B'; to[1] = 'M';
    p32(to + 2, 54 + 35 * 4); p32(to + 10, 54); p32(to + 14, 40); p32(to + 18, 7); p32(to + 22, 5);
    to[26] = 1; to[28] = 32; p32(to + 38, wppm); p32(to + 42, hppm);
    for (i = 0; i < 35; i++) p32(to + 54 + i * 4, 0x00050b13u * (DWORD)i + 0x00102030u * (DWORD)(i % 3));
    GlobalUnlock(block);
    CreateStreamOnHGlobal(block, 1, &stream);
    GdipCreateBitmapFromStream(stream, &image);
    return image;
}
void entry(void) {
    static const DWORD PPM[10] = {0, 2835, 3779, 3780, 3781, 3937, 1890, 7559, 11811, 4000};
    DWORD token; int k, m, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    SetLastError(MARK);
    for (k = 0; k < 10; k++) for (m = 0; m < 2; m++) {
        GPOBJ image = load(PPM[k], k == 5 ? 3780 : PPM[k]), canvas = 0, g = 0;
        DWORD dx = 0, dy = 0, st;
        for (i = 0; i < 1024; i++) px[i] = 0;
        GdipGetImageHorizontalResolution(image, &dx);
        GdipGetImageVerticalResolution(image, &dy);
        GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)px, &canvas);
        GdipGetImageGraphicsContext(canvas, &g);
        if (m) GdipSetInterpolationMode(g, 5);
        st = GdipDrawImageI(g, image, 2, 3);
        GdipDeleteGraphics(g);
        GdipDisposeImage(canvas);
        GdipDisposeImage(image);
        say("r "); say_hex(PPM[k]); say(" "); say_hex((DWORD)m); say(" "); say_status(st); say(" "); say_hex(dx); say(" "); say_hex(dy); end_line();
        for (i = 0; i < 1024; i++) if (px[i]) { say("p "); say_hex((DWORD)i); say(" "); say_hex(px[i]); end_line(); }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
