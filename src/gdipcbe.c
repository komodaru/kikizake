/* 読んだ絵を読んだり書いたりした後の、GdipCloneBitmapArea の写しの旗。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCloneBitmapAreaI(int x, int y, int w, int h, DWORD format, GPOBJ source, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageRawFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipLoadImageFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, DWORD format, unsigned char *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawImageI(GPOBJ g, GPOBJ image, int x, int y);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipCloneImage(GPOBJ image, GPOBJ *made);
IMPORT void *WINAPI SHCreateMemStream(const void *data, DWORD size);
#include "wicfiles.h"

static void flags_of(GPOBJ made) {
    DWORD v = 0, raw[4] = {0, 0, 0, 0};
    GdipGetImageFlags(made, &v);
    GdipGetImageRawFormat(made, raw);
    say(" "); say_hex(v); say(":"); say_hex(raw[0] & 0xff);
}

static void row(const char *name, GPOBJ image) {
    static const DWORD F[3] = {0x21808, 0x22009, 0x26200a};
    int i, part;
    say(name); flags_of(image);
    for (part = 0; part < 2; part++) {
        for (i = 0; i < 3; i++) {
            GPOBJ made = 0;
            DWORD s = GdipCloneBitmapAreaI(0, 0, part ? 4 : 5, 4, F[i], image, &made);
            if (s != 0) { say(" !"); say_dec(s); continue; }
            flags_of(made);
            GdipDisposeImage(made);
        }
    }
    end_line();
    gp_flush();
}

static DWORD canvas[64];

void entry(void) {
    DWORD token = gp_start(), k;
    GPOBJ image = 0, other = 0, g = 0, copy = 0;
    static const char *names[] = {"load", "getpixel", "lockread", "drawn", "graphics", "cloned", "writecopy"};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (k = 0; k < 7; k++) {
        DWORD c;
        BITMAPDATA data;
        void *stream = SHCreateMemStream(small, files[0].size);
        GdipLoadImageFromStream(stream, &image);
        if (k == 1) GdipBitmapGetPixel(image, 0, 0, &c);
        if (k == 2) { GdipBitmapLockBits(image, 0, 1, 0x21808, &data); GdipBitmapUnlockBits(image, &data); }
        if (k == 3) { GdipCreateBitmapFromScan0(8, 8, 32, 0x26200a, (unsigned char *)canvas, &other); GdipGetImageGraphicsContext(other, &g); GdipDrawImageI(g, image, 0, 0); GdipDeleteGraphics(g); GdipDisposeImage(other); }
        if (k == 4) { GdipGetImageGraphicsContext(image, &g); GdipDeleteGraphics(g); }
        if (k == 5) { GdipCloneImage(image, &copy); }
        if (k == 6) { GdipCloneImage(image, &copy); GdipBitmapSetPixel(copy, 0, 0, 0xff010203); row("copy", copy); }
        row(names[k], image);
        GdipDisposeImage(image);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
