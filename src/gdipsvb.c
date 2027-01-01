/* GdipSaveImageToFile (BMP) の測定: 絵の種類ごとに書かれるファイルのバイトを書く。 */
#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdi.h"

typedef unsigned short WCHAR;
typedef struct {
    DWORD a;
    WORD b, c;
    BYTE d[8];
} CLSID;

IMPORT DWORD WINAPI GdipBitmapSetPixel(GPOBJ image, int x, int y, DWORD color);
IMPORT DWORD WINAPI GdipSaveImageToFile(GPOBJ image, const WCHAR *file, const CLSID *encoder, const void *params);
IMPORT DWORD WINAPI GdipBitmapSetResolution(GPOBJ image, DWORD x, DWORD y);
IMPORT HANDLE WINAPI CreateFileA(const char *name, DWORD access, DWORD share, void *security, DWORD disposition, DWORD flags, HANDLE model);
IMPORT BOOL WINAPI ReadFile(HANDLE file, void *data, DWORD size, DWORD *read, void *overlapped);
IMPORT BOOL WINAPI CloseHandle(HANDLE object);
IMPORT BOOL WINAPI DeleteFileA(const char *name);

static const CLSID BMP_ENCODER = {0x557cf400, 0x1a04, 0x11d3, {0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e}};
static const CLSID OTHER = {0x12345678, 0x1a04, 0x11d3, {0x9a, 0x73, 0x00, 0x00, 0xf8, 0x1e, 0xf3, 0x2e}};
static const WCHAR WIDE[] = {'s', 'a', 'k', 'e', '_', 's', 'a', 'v', '.', 'b', 'm', 'p', 0};
static const WCHAR MISSING[] = {'n', 'o', 'd', 'i', 'r', '\\', 'x', '.', 'b', 'm', 'p', 0};
static const WCHAR EMPTY[] = {0};
#define NARROW "sake_sav.bmp"

static void dump(void) {
    static DWORD words[700];
    DWORD got = 0, i;
    HANDLE file = CreateFileA(NARROW, 0x80000000u, 1, NULL, 3, 0, NULL);
    for (i = 0; i < 700; i++) {
        words[i] = 0;
    }
    if (file == (HANDLE)(DWORD)-1) {
        say("nofile");
        end_line();
        return;
    }
    ReadFile(file, words, sizeof words, &got, NULL);
    CloseHandle(file);
    say("file");
    say_dec(got);
    end_line();
    for (i = 0; i < (got + 3) / 4; i++) {
        say_words(&words[i], 1);
        if (i % 8 == 7) {
            end_line();
        }
    }
    end_line();
}

static void save(const char *name, GPOBJ image, const WCHAR *path, const CLSID *encoder) {
    say(name);
    end_line();
    SetLastError(MARK);
    say_status(GdipSaveImageToFile(image, path, encoder, NULL));
    end_line();
    gp_flush();
    dump();
    gp_flush();
    DeleteFileA(NARROW);
}

static GPOBJ make(int w, int h, DWORD format, int alpha) {
    static unsigned char data[40 * 40 * 8];
    GPOBJ image = NULL;
    int i, stride = ((w * (int)((format >> 8) & 0xff) + 31) / 32) * 4;
    for (i = 0; i < (int)sizeof data; i++) {
        data[i] = (unsigned char)(i * 37 + 11);
    }
    if (alpha != 0 && (format == 0x26200a || format == 0xe200b)) {
        for (i = 3; i < stride * h; i += 4) {
            data[i] = 255;
        }
    }
    GdipCreateBitmapFromScan0(w, h, stride, format, data, &image);
    return image;
}

static unsigned char user[4096];

static GPOBJ over(int w, int h, int stride, DWORD format) {
    GPOBJ image = NULL;
    int i;
    for (i = 0; i < 4096; i++) {
        user[i] = (unsigned char)(i * 37 + 11);
    }
    GdipCreateBitmapFromScan0(w, h, stride, format, stride < 0 ? user + 2048 : user, &image);
    return image;
}

static void once(const char *name, GPOBJ image) {
    save(name, image, WIDE, &BMP_ENCODER);
    GdipDisposeImage(image);
}

void entry(void) {
    DWORD token, format;
    GPOBJ image;
    BITMAPDATA locked;
    int i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    once("wide_stride", over(3, 2, 20, 0x21808));
    once("negative", over(3, 2, -20, 0x21808));
    once("wide_stride_argb", over(2, 2, 16, 0x26200a));
    once("wide_stride_555", over(3, 2, 16, 0x21005));
    once("wide_stride_1555", over(3, 2, 16, 0x61007));
    once("wide_stride_48", over(1, 2, 16, 0x10300c));
    for (format = 0; format < 2; format++) {
        image = NULL;
        GdipCreateBitmapFromScan0(3, 2, 0, format ? 0x61007 : 0x21808, NULL, &image);
        GdipBitmapSetPixel(image, 0, 0, 0xff102030u);
        GdipBitmapSetPixel(image, 2, 1, 0x80405060u);
        once(format ? "own_1555" : "own_rgb24", image);
    }
    image = over(3, 2, 12, 0x21808);
    GdipBitmapLockBits(image, NULL, 3, 0x26200a, &locked);
    ((DWORD *)locked.scan0)[0] = 0xff112233u;
    save("locked_written", image, WIDE, &BMP_ENCODER);
    GdipBitmapUnlockBits(image, &locked);
    once("after_unlock", image);
    {
        static const unsigned char values[6] = {0, 10, 100, 128, 200, 255};
        static unsigned short wide[6 * 3];
        for (i = 0; i < 18; i++) {
            wide[i] = (unsigned short)(values[i % 6] * 32);
        }
        image = NULL;
        GdipCreateBitmapFromScan0(6, 1, 36, 0x10300c, (unsigned char *)wide, &image);
        once("values_48", image);
    }
    {
        static unsigned short five[4] = {0x0000, 0xffff, 0x8421, 0x7c00};
        image = NULL;
        GdipCreateBitmapFromScan0(4, 1, 8, 0x61007, (unsigned char *)five, &image);
        once("values_1555", image);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
