/* GdipSaveImageToStream と GdipSaveImageToFile の JPEG の符号化器: 絵の色の並び・解像度・画質の引数ごとの書かれるファイルと、状態と最後のエラーを書く。 */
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
static const unsigned char JPEG[16] = {0x01,0xf4,0x7c,0x55,0x04,0x1a,0xd3,0x11,0x9a,0x73,0x00,0x00,0xf8,0x1e,0xf3,0x2e};
static DWORD px[32 * 24];
typedef struct { DWORD count; unsigned char guid[16]; DWORD number, type; DWORD *value; } PARAMS;
IMPORT DWORD WINAPI GdipBitmapSetResolution(GPOBJ image, REAL x, REAL y);
IMPORT void WINAPI SetLastError(DWORD code);
IMPORT DWORD WINAPI GetLastError(void);
IMPORT DWORD WINAPI GdipBitmapSetResolution(GPOBJ image, REAL x, REAL y);
IMPORT DWORD WINAPI GdipSaveImageToStream(GPOBJ image, void *stream, const void *id, const void *params);
IMPORT void WINAPI SetLastError(DWORD code);
IMPORT DWORD WINAPI GetLastError(void);
IMPORT DWORD WINAPI GdipCreateBitmapFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
static const unsigned char PNGID[16] = {0x06,0xf4,0x7c,0x55,0x04,0x1a,0xd3,0x11,0x9a,0x73,0x00,0x00,0xf8,0x1e,0xf3,0x2e};
typedef long (__stdcall *SEEKTO)(void *, DWORD, long, DWORD, DWORD *);
static void *encode(GPOBJ image, const void *id) {
    void *stream = 0; CreateStreamOnHGlobal(0, 1, &stream);
    GdipSaveImageToStream(image, stream, id, 0);
    return stream;
}
static void round_trip(const char *name, DWORD format, int w, int h, const void *first, const void *second) {
    GPOBJ image = 0, loaded = 0; void *stream, *again; DWORD pos[2], f = 0, s;
    GdipCreateBitmapFromScan0(w, h, 128, format, px, &image);
    stream = encode(image, first);
    ((SEEKTO)(*(void ***)stream)[5])(stream, 0, 0, 0, pos);
    s = GdipCreateBitmapFromStream(stream, &loaded);
    GdipGetImagePixelFormat(loaded, &f);
    say(name); say(" load "); say_dec(s); say(" format "); say_hex(f); end_line();
    again = 0; CreateStreamOnHGlobal(0, 1, &again);
    SetLastError(0xabcd);
    s = GdipSaveImageToStream(loaded, again, second, 0);
    say(name); say(" save "); say_dec(s); say(" last "); say_dec(GetLastError()); end_line();
    dump(name, again);
}
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    int x, y;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (y = 0; y < 24; y++) for (x = 0; x < 32; x++) px[y * 32 + x] = 0xff000000u | (DWORD)((x * 8) << 16) | (DWORD)((y * 11) << 8) | (DWORD)(((x ^ y) & 7) * 36);
    round_trip("jj", 0x22009, 16, 8, JPEG, JPEG);
    round_trip("jp", 0x22009, 16, 8, JPEG, PNGID);
    round_trip("pj", 0x26200a, 16, 8, PNGID, JPEG);
    round_trip("pp", 0x26200a, 16, 8, PNGID, PNGID);
    round_trip("p24j", 0x21808, 16, 8, PNGID, JPEG);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
