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

IMPORT DWORD WINAPI GdipLoadImageFromFile(const WCHAR *file, GPOBJ *image);
IMPORT BOOL WINAPI WriteFile(HANDLE file, const void *data, DWORD size, DWORD *written, void *overlapped);

static void fill(void) {
    static DWORD junk[100];
    DWORD done;
    HANDLE file = CreateFileA(NARROW, 0x40000000u, 0, NULL, 2, 0, NULL);
    int i;
    for (i = 0; i < 100; i++) {
        junk[i] = 0x11111111u * (i % 16);
    }
    WriteFile(file, junk, 150, &done, NULL);
    CloseHandle(file);
}

static void over(const char *name, GPOBJ image, const CLSID *encoder, const void *params) {
    say(name);
    end_line();
    fill();
    SetLastError(MARK);
    say_status(GdipSaveImageToFile(image, WIDE, encoder, params));
    end_line();
    gp_flush();
    dump();
    gp_flush();
    DeleteFileA(NARROW);
}

void entry(void) {
    static const DWORD none[1] = {0};
    static unsigned char data[64];
    DWORD token;
    GPOBJ image = NULL, loaded = NULL, deep = NULL, grey = NULL;
    HANDLE held;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    GdipCreateBitmapFromScan0(1, 1, 4, 0x26200a, data, &image);
    GdipCreateBitmapFromScan0(1, 1, 4, 0x101004, data, &grey);
    over("overwrite", image, &BMP_ENCODER, NULL);
    over("other_encoder", image, &OTHER, NULL);
    over("gray16", grey, &BMP_ENCODER, NULL);
    over("empty_params", image, &BMP_ENCODER, none);
    say("held");
    end_line();
    fill();
    held = CreateFileA(NARROW, 0x80000000u, 0, NULL, 3, 0, NULL);
    SetLastError(MARK);
    say_status(GdipSaveImageToFile(image, WIDE, &BMP_ENCODER, NULL));
    end_line();
    CloseHandle(held);
    gp_flush();
    dump();
    gp_flush();
    DeleteFileA(NARROW);
    say("loaded");
    end_line();
    GdipSaveImageToFile(image, WIDE, &BMP_ENCODER, NULL);
    SetLastError(MARK);
    say_status(GdipLoadImageFromFile(WIDE, &loaded));
    SetLastError(MARK);
    say_status(GdipSaveImageToFile(loaded, WIDE, &BMP_ENCODER, NULL));
    end_line();
    gp_flush();
    dump();
    gp_flush();
    GdipDisposeImage(loaded);
    DeleteFileA(NARROW);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
