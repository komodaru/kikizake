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

void entry(void) {
    DWORD token;
    GPOBJ image, other;
    BITMAPDATA locked;
    static const struct {
        const char *name;
        DWORD format;
        int alpha;
    } KINDS[] = {{"argb", 0x26200a, 0}, {"pargb", 0xe200b, 0}, {"rgb32", 0x22009, 0}, {"rgb24", 0x21808, 0}, {"rgb555", 0x21005, 0}, {"rgb565", 0x21006, 0}, {"argb1555", 0x61007, 0}, {"indexed1", 0x30101, 0}, {"indexed4", 0x30402, 0}, {"indexed8", 0x30803, 0}, {"rgb48", 0x10300c, 0}, {"argb64", 0x34400d, 0}, {"gray16", 0x101004, 0}};
    DWORD i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (i = 0; i < sizeof KINDS / sizeof KINDS[0]; i++) {
        image = make(5, 3, KINDS[i].format, KINDS[i].alpha);
        save(KINDS[i].name, image, WIDE, &BMP_ENCODER);
        GdipDisposeImage(image);
    }
    image = make(3, 2, 0x21808, 0);
    GdipBitmapSetResolution(image, 0x43160000u, 0x42910000u);
    save("resolution", image, WIDE, &BMP_ENCODER);
    save("twice", image, WIDE, &BMP_ENCODER);
    save("missing_dir", image, MISSING, &BMP_ENCODER);
    save("empty_name", image, EMPTY, &BMP_ENCODER);
    save("other_encoder", image, WIDE, &OTHER);
    save("null_name", image, NULL, &BMP_ENCODER);
    save("null_encoder", image, WIDE, NULL);
    save("null_image", NULL, WIDE, &BMP_ENCODER);
    GdipBitmapLockBits(image, NULL, 1, 0x21808, &locked);
    save("locked", image, WIDE, &BMP_ENCODER);
    GdipBitmapUnlockBits(image, &locked);
    GdipDisposeImage(image);
    (void)other;
    GdiplusShutdown(token);
    SetLastError(MARK);
    say_status(GdipSaveImageToFile(image, WIDE, &BMP_ENCODER, NULL));
    end_line();
    gp_flush();
    ExitProcess(42);
}
