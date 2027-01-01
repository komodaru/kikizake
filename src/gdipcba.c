/* GdipCloneBitmapArea(I)、GdipGetImageRawFormat、GdipGetDpiX と Y の状態と値。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCloneBitmapAreaI(int x, int y, int w, int h, DWORD format, GPOBJ source, GPOBJ *made);
IMPORT DWORD WINAPI GdipCloneBitmapArea(DWORD x, DWORD y, DWORD w, DWORD h, DWORD format, GPOBJ source, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageRawFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageHeight(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageHorizontalResolution(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipBitmapSetResolution(GPOBJ image, DWORD x, DWORD y);
IMPORT DWORD WINAPI GdipGetDpiX(GPOBJ g, DWORD *v);
IMPORT DWORD WINAPI GdipGetDpiY(GPOBJ g, DWORD *v);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int unit);

static DWORD src[64];

static void info(GPOBJ made) {
    DWORD v[5] = {0, 0, 0, 0, 0};
    int x, y;
    GdipGetImageWidth(made, &v[0]);
    GdipGetImageHeight(made, &v[1]);
    GdipGetImagePixelFormat(made, &v[2]);
    GdipGetImageFlags(made, &v[3]);
    GdipGetImageHorizontalResolution(made, &v[4]);
    say_words(v, 5);
    for (y = 0; y < (int)v[1] && y < 8; y++) {
        for (x = 0; x < (int)v[0] && x < 8; x++) {
            DWORD c = 0xdeadbeef;
            GdipBitmapGetPixel(made, x, y, &c);
            say(" "); say_hex(c);
        }
    }
    end_line();
}

static void area(const char *name, int x, int y, int w, int h, DWORD format, GPOBJ source) {
    GPOBJ made = (GPOBJ)0x1234;
    say(name); say(" "); SetLastError(MARK);
    say_status(GdipCloneBitmapAreaI(x, y, w, h, format, source, &made));
    say(" "); say_hex((DWORD)(made != (GPOBJ)0x1234 && made != 0));
    say(" "); say_hex((DWORD)(made == 0));
    if (made != 0 && made != (GPOBJ)0x1234) { info(made); GdipDisposeImage(made); } else end_line();
}

void entry(void) {
    DWORD token = gp_start(), v;
    GPOBJ image = 0, idx = 0, g = 0, made = 0;
    DWORD raw[4];
    int i;
    static const struct { int unit; } U[5] = {{2}, {3}, {4}, {5}, {6}};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 64; i++) src[i] = 0x01020304u * (i % 60) + 0x80000000u;
    GdipCreateBitmapFromScan0(8, 8, 32, 0x26200a, (unsigned char *)src, &image);
    area("inner", 1, 2, 3, 4, 0x26200a, image);
    area("whole", 0, 0, 8, 8, 0x26200a, image);
    area("rgb24", 0, 0, 2, 2, 0x21808, image);
    area("pargb", 0, 0, 2, 2, 0xe200b, image);
    area("rgb565", 0, 0, 2, 2, 0x21006, image);
    area("idx8", 0, 0, 2, 2, 0x30803, image);
    area("zero", 0, 0, 0, 2, 0x26200a, image);
    area("neg", -1, 0, 2, 2, 0x26200a, image);
    area("past", 7, 7, 2, 2, 0x26200a, image);
    area("negw", 0, 0, -2, 2, 0x26200a, image);
    area("undefined", 0, 0, 2, 2, 0, image);
    area("badformat", 0, 0, 2, 2, 0x1234, image);
    area("nullsrc", 0, 0, 2, 2, 0x26200a, 0);
    say("nullout "); SetLastError(MARK); say_status(GdipCloneBitmapAreaI(0, 0, 2, 2, 0x26200a, image, 0)); end_line();
    made = 0;
    say("float "); say_status(GdipCloneBitmapArea(0x3fc00000, 0x3f000000, 0x40200000, 0x40200000, 0x26200a, image, &made)); say(" "); if (made) { info(made); GdipDisposeImage(made); } else end_line();
    GdipBitmapSetResolution(image, 0x43000000, 0x43000000);
    area("resolution", 0, 0, 2, 2, 0x26200a, image);
    for (i = 0; i < 4; i++) raw[i] = 0;
    say("raw "); say_status(GdipGetImageRawFormat(image, raw)); say_words(raw, 4); end_line();
    say("rawnull "); say_status(GdipGetImageRawFormat(image, 0)); say_status(GdipGetImageRawFormat(0, raw)); end_line();
    GdipGetImageGraphicsContext(image, &g);
    for (i = 0; i < 5; i++) {
        GdipSetPageUnit(g, U[i].unit);
        v = 0; say("dpi "); say_dec(U[i].unit); say(" "); say_status(GdipGetDpiX(g, &v)); say(" "); say_hex(v);
        v = 0; say_status(GdipGetDpiY(g, &v)); say(" "); say_hex(v); end_line();
    }
    say("dpinull "); say_status(GdipGetDpiX(g, 0)); say_status(GdipGetDpiX(0, &v)); say_status(GdipGetDpiY(0, &v)); end_line();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
