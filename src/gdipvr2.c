#include "gdiplus.h"
#include "variants.h"

typedef unsigned char PIXEL_BYTE;

IMPORT DWORD WINAPI GdipLoadImageFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipGetImageType(GPOBJ image, DWORD *type);
IMPORT DWORD WINAPI GdipGetImageRawFormat(GPOBJ image, DWORD *guid);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageHeight(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageHorizontalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageVerticalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImagePaletteSize(GPOBJ image, int *value);
IMPORT DWORD WINAPI GdipGetImagePalette(GPOBJ image, DWORD *palette, int size);
IMPORT DWORD WINAPI GdipBitmapGetPixel(GPOBJ image, int x, int y, DWORD *color);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT long WINAPI CreateStreamOnHGlobal(void *memory, DWORD delete_on_release, void **stream);
IMPORT void *WINAPI GlobalAlloc(unsigned flags, DWORD size);
IMPORT void *WINAPI GlobalLock(void *memory);
IMPORT BOOL WINAPI GlobalUnlock(void *memory);

static DWORD palette[300];

static void value(const char *name, DWORD status, DWORD v) {
    say(" ");
    say(name);
    say("=");
    say_dec(status);
    say(":");
    say_hex(v);
}

static void load(const char *name, const unsigned char *data, DWORD size) {
    void *block = GlobalAlloc(2, size), *stream = NULL;
    unsigned char *to = GlobalLock(block);
    DWORD i, x, y, w = 0, h = 0, v = 0, s;
    int bytes = 0;
    GPOBJ image = NULL;
    for (i = 0; i < size; i++) {
        to[i] = data[i];
    }
    GlobalUnlock(block);
    CreateStreamOnHGlobal(block, 1, &stream);
    say(name);
    SetLastError(MARK);
    s = GdipLoadImageFromStream(stream, &image);
    say(" load=");
    say_status(s);
    if (s == 0) {
        DWORD guid[4] = {0, 0, 0, 0};
        v = UNSET; s = GdipGetImageType(image, &v); value("type", s, v);
        s = GdipGetImageRawFormat(image, guid); value("raw", s, guid[0]);
        v = UNSET; s = GdipGetImagePixelFormat(image, &v); value("fmt", s, v);
        s = GdipGetImageWidth(image, &w); value("w", s, w);
        s = GdipGetImageHeight(image, &h); value("h", s, h);
        v = UNSET; s = GdipGetImageFlags(image, &v); value("flags", s, v);
        v = UNSET; s = GdipGetImageHorizontalResolution(image, &v); value("xres", s, v);
        v = UNSET; s = GdipGetImageVerticalResolution(image, &v); value("yres", s, v);
        s = GdipGetImagePaletteSize(image, &bytes); value("psize", s, (DWORD)bytes);
        if (bytes > 0 && bytes <= (int)sizeof palette) {
            s = GdipGetImagePalette(image, palette, bytes);
            say(" pal=");
            say_dec(s);
            say_words(palette, bytes / 4 < 12 ? bytes / 4 : 12);
        }
        say(" px");
        for (y = 0; y < h && y < 8; y++) {
            for (x = 0; x < w && x < 8; x++) {
                v = UNSET;
                GdipBitmapGetPixel(image, (int)x, (int)y, &v);
                say(" ");
                say_hex(v);
            }
        }
        GdipDisposeImage(image);
    }
    end_line();
    gp_flush();
}

void entry(void) {
    DWORD i, at = 0, token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (i = 0; i < sizeof files / sizeof files[0]; i++) {
        load(files[i].name, small + at, files[i].size);
        at += files[i].size;
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
