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
IMPORT DWORD WINAPI GdipBitmapSetResolution(GPOBJ image, REAL x, REAL y);
IMPORT void WINAPI SetLastError(DWORD code);
IMPORT DWORD WINAPI GetLastError(void);
static unsigned char raw[64 * 32 * 8];
IMPORT void WINAPI SetLastError(DWORD code);
IMPORT DWORD WINAPI GetLastError(void);
IMPORT DWORD WINAPI GdipSaveImageToFile(GPOBJ image, const unsigned short *file, const void *id, const void *params);
IMPORT void *WINAPI CreateFileA(const char *name, DWORD access, DWORD share, void *security, DWORD disposition, DWORD flags, void *model);
IMPORT DWORD WINAPI GetFileSize(void *file, DWORD *high);
IMPORT BOOL WINAPI CloseHandle(void *object);
IMPORT BOOL WINAPI DeleteFileA(const char *name);
static const unsigned char BMPID[16] = {0x00,0xf4,0x7c,0x55,0x04,0x1a,0xd3,0x11,0x9a,0x73,0x00,0x00,0xf8,0x1e,0xf3,0x2e};
static const unsigned short W[] = {'j','p','.','t','m','p',0};
static void report(const char *name, GPOBJ image, const void *id, const void *params) {
    DWORD s, e; void *f;
    DeleteFileA("jp.tmp");
    SetLastError(0xabcd);
    s = GdipSaveImageToFile(image, W, id, params);
    e = GetLastError();
    say(name); say(" save "); say_dec(s); say(" last "); say_dec(e);
    f = CreateFileA("jp.tmp", 0x80000000u, 1, 0, 3, 0, 0);
    if (f == (void *)(__UINTPTR_TYPE__)-1) say(" nofile"); else { say(" size "); say_dec(GetFileSize(f, 0)); CloseHandle(f); }
    end_line();
}
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    static const unsigned char QUALITY[16] = {0xb5,0xe4,0x5b,0x1d,0x4a,0xfa,0x2d,0x45,0x9c,0xdd,0x5d,0xb3,0x51,0x05,0xe7,0xeb};
    PARAMS p; int x, y, i; DWORD q = 80; GPOBJ image = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (y = 0; y < 24; y++) for (x = 0; x < 32; x++) px[y * 32 + x] = 0xff000000u | (DWORD)((x * 8) << 16) | (DWORD)((y * 11) << 8);
    GdipCreateBitmapFromScan0(8, 8, 128, 0x22009, px, &image);
    p.count = 0; p.number = 1; p.type = 4; p.value = &q;
    for (i = 0; i < 16; i++) p.guid[i] = QUALITY[i];
    report("count0", image, JPEG, &p);
    report("jpeg1", image, JPEG, 0);
    report("jpeg2", image, JPEG, 0);
    report("bmp1", image, BMPID, 0);
    report("bmp2", image, BMPID, 0);
    p.count = 1; p.type = 3; report("type3", image, JPEG, &p);
    p.type = 4; report("q80", image, JPEG, &p);
    DeleteFileA("jp.tmp");
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
