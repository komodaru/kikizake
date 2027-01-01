/* 読んだ絵と他の形式の絵の GdipGetImageRawFormat と GdipCloneBitmapArea。 */
#include "gdiplus.h"
#include "wicfiles.h"
#include "gdipimages.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCloneBitmapAreaI(int x, int y, int w, int h, DWORD format, GPOBJ source, GPOBJ *made);
IMPORT DWORD WINAPI GdipCloneBitmapArea(DWORD x, DWORD y, DWORD w, DWORD h, DWORD format, GPOBJ source, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageRawFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageHeight(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageHorizontalResolution(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImagePaletteSize(GPOBJ image, int *v);
IMPORT DWORD WINAPI GdipLoadImageFromStream(void *stream, GPOBJ *image);
IMPORT void *WINAPI SHCreateMemStream(const void *data, DWORD size);

static void info(GPOBJ made) {
    DWORD v[5] = {0, 0, 0, 0, 0}, raw[4] = {0, 0, 0, 0};
    int x, y, psize = 0;
    GdipGetImageWidth(made, &v[0]);
    GdipGetImageHeight(made, &v[1]);
    GdipGetImagePixelFormat(made, &v[2]);
    GdipGetImageFlags(made, &v[3]);
    GdipGetImageHorizontalResolution(made, &v[4]);
    say_words(v, 5);
    say(" raw "); say_status(GdipGetImageRawFormat(made, raw)); say(" "); say_hex(raw[0]);
    say(" pal "); say_dec(GdipGetImagePaletteSize(made, &psize)); say(" "); say_dec((DWORD)psize);
    for (y = 0; y < (int)v[1] && y < 4; y++) {
        for (x = 0; x < (int)v[0] && x < 8; x++) {
            DWORD c = 0xdeadbeef;
            GdipBitmapGetPixel(made, x, y, &c);
            say(" "); say_hex(c);
        }
    }
    end_line();
    gp_flush();
}

static void one(const char *name, const unsigned char *data, DWORD size) {
    GPOBJ image = 0, made = 0;
    DWORD format = 0, w = 0, h = 0, s;
    void *stream = SHCreateMemStream(data, size);
    if (GdipLoadImageFromStream(stream, &image) != 0 || image == 0) return;
    say(name); say(" "); info(image);
    GdipGetImageWidth(image, &w);
    GdipGetImageHeight(image, &h);
    GdipGetImagePixelFormat(image, &format);
    s = GdipCloneBitmapAreaI(0, 0, (int)w, (int)h, format, image, &made);
    say(" same "); say_status(s); say(" "); if (s == 0) { info(made); GdipDisposeImage(made); } else end_line();
    made = 0;
    s = GdipCloneBitmapAreaI(1, 0, (int)w - 1, 1, 0x26200a, image, &made);
    say(" argb "); say_status(s); say(" "); if (s == 0) { info(made); GdipDisposeImage(made); } else end_line();
    GdipDisposeImage(image);
}

static DWORD bits(int quarters) { union { float f; DWORD d; } u; u.f = (float)quarters / 4.0f; return u.d; }

int _fltused;
static DWORD src[64];

void entry(void) {
    DWORD token = gp_start(), i, at_ = 0;
    GPOBJ image = 0, made = 0;
    static const int AREA[][4] = {{2, 2, 4, 4}, {3, 3, 4, 4}, {5, 5, 6, 6}, {6, 6, 10, 10}, {7, 0, 4, 4}, {26, 26, 6, 6}, {27, 0, 5, 5}, {0, 0, 1, 1}, {0, 0, 2, 2}, {4, 0, 1, 4}, {-1, 0, 8, 8}, {-2, 0, 8, 8}, {0, 0, 32, 32}, {0, 0, 33, 32}, {0, 0, 34, 32}, {2, 2, 9, 9}};
    static const DWORD FROM[] = {0x21808, 0x22009, 0x26200a, 0xe200b, 0x21005, 0x21006, 0x61007, 0x30803};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < 64; i++) src[i] = 0x01020304u * (i % 60) + 0x80000000u;
    for (i = 0; i < sizeof files / sizeof files[0]; i++) { one(files[i].name, small + at_, files[i].size); at_ += files[i].size; }
    at_ = 0;
    for (i = 0; i < sizeof extras / sizeof extras[0]; i++) { one(extras[i].name, more + at_, extras[i].size); at_ += extras[i].size; }
    GdipCreateBitmapFromScan0(8, 8, 32, 0x26200a, (unsigned char *)src, &image);
    for (i = 0; i < sizeof AREA / sizeof AREA[0]; i++) {
        DWORD s;
        made = 0;
        s = GdipCloneBitmapArea(bits(AREA[i][0]), bits(AREA[i][1]), bits(AREA[i][2]), bits(AREA[i][3]), 0x26200a, image, &made);
        say("f "); say_dec(i); say(" "); say_status(s); say(" "); if (s == 0) { info(made); GdipDisposeImage(made); } else end_line();
    }
    for (i = 0; i < sizeof FROM / sizeof FROM[0]; i++) {
        GPOBJ other = 0;
        DWORD s = GdipCloneBitmapAreaI(0, 0, 4, 2, FROM[i], image, &other);
        int j;
        if (s != 0) continue;
        say("from "); say_hex(FROM[i]); say(" "); info(other);
        for (j = 0; j < 8; j++) {
            made = 0;
            s = GdipCloneBitmapAreaI(0, 0, 4, 2, FROM[j], other, &made);
            say(" to "); say_hex(FROM[j]); say(" "); say_status(s); say(" "); if (s == 0) { info(made); GdipDisposeImage(made); } else end_line();
        }
        GdipDisposeImage(other);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
