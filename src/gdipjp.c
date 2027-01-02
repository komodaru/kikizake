#include "gdiplus.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ brush);
IMPORT DWORD WINAPI GdipFillRectangleI(GPOBJ g, GPOBJ brush, int x, int y, int w, int h);
IMPORT long WINAPI CreateStreamOnHGlobal(void *memory, DWORD delete_on_release, void **stream);
IMPORT long WINAPI GetHGlobalFromStream(void *stream, void **memory);
IMPORT void *WINAPI GlobalLock(void *memory);
IMPORT void *WINAPI GetDC(void *window);
typedef long (__stdcall *SEEK)(void *, DWORD, long, DWORD, DWORD *);
static DWORD size_of(void *stream) {
    DWORD pos[2] = {0, 0};
    ((SEEK)(*(void ***)stream)[5])(stream, 0, 0, 1, pos);
    return pos[0];
}
static void dump(const char *name, void *stream) {
    void *memory = 0; unsigned char *at; DWORD n = size_of(stream), i;
    GetHGlobalFromStream(stream, &memory); at = GlobalLock(memory);
    say(name); say(" size "); say_dec(n); end_line();
    for (i = 0; i < n; i += 4) {
        say_hex(*(DWORD *)(at + i)); say((i & 31) == 28 ? "\r\n" : " ");
    }
    end_line();
}
IMPORT DWORD WINAPI GdipCreateBitmapFromScan0(int w, int h, int stride, int format, void *scan0, GPOBJ *made);
IMPORT DWORD WINAPI GdipSaveImageToStream(GPOBJ image, void *stream, const void *id, const void *params);
static const unsigned char JPEG[16] = {0x01,0xf4,0x7c,0x55,0x04,0x1a,0xd3,0x11,0x9a,0x73,0x00,0x00,0xf8,0x1e,0xf3,0x2e};
static DWORD px[32 * 24];
typedef struct { DWORD count; unsigned char guid[16]; DWORD number, type; DWORD *value; } PARAMS;
static void save(const char *name, int w, int h, int format, int quality) {
    void *stream = 0; GPOBJ image = 0; DWORD q = (DWORD)quality; DWORD s;
    static const unsigned char QUALITY[16] = {0xb5,0xe4,0x5b,0x1d,0x4a,0xfa,0x2d,0x45,0x9c,0xdd,0x5d,0xb3,0x51,0x05,0xe7,0xeb};
    PARAMS params; int i;
    params.count = 1; params.number = 1; params.type = 4; params.value = &q;
    for (i = 0; i < 16; i++) params.guid[i] = QUALITY[i];
    CreateStreamOnHGlobal(0, 1, &stream);
    GdipCreateBitmapFromScan0(w, h, 32 * 4, format, px, &image);
    s = GdipSaveImageToStream(image, stream, JPEG, quality < 0 ? 0 : (const void *)&params);
    say(name); say(" save "); say_dec(s); end_line();
    dump(name, stream);
    GdipDisposeImage(image);
}
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int x, y;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (y = 0; y < 24; y++) for (x = 0; x < 32; x++) px[y * 32 + x] = 0xff000000u | (DWORD)((x * 8) << 16) | (DWORD)((y * 11) << 8) | (DWORD)(((x ^ y) & 7) * 36);
    save("argb", 13, 9, 0x26200a, -1);
    save("rgb32", 13, 9, 0x22009, -1);
    save("q50", 24, 16, 0x26200a, 50);
    save("q100", 8, 8, 0x26200a, 100);
    save("q10", 32, 24, 0x26200a, 10);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
