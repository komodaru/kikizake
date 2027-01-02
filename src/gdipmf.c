#include "gdiplus.h"
IMPORT DWORD WINAPI GdipRecordMetafileStream(void *stream, void *hdc, int type, const void *frame, int unit, const void *desc, GPOBJ *made);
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
static void run(const char *name, int type, int fill, const void *frame, int unit, void *dc) {
    void *stream = 0; GPOBJ mf = 0, g = 0, brush = 0; DWORD s;
    CreateStreamOnHGlobal(0, 1, &stream);
    say(name); say(" record "); say_dec(GdipRecordMetafileStream(stream, dc, type, frame, unit, 0, &mf)); end_line();
    say(name); say(" before "); say_dec(size_of(stream)); end_line();
    s = GdipGetImageGraphicsContext(mf, &g); say(name); say(" graphics "); say_dec(s); end_line();
    if (fill) {
        GdipCreateSolidFill(0xff112233u, &brush);
        say(name); say(" fill "); say_dec(GdipFillRectangleI(g, brush, 3, 4, 10, 20)); end_line();
        GdipDeleteBrush(brush);
    }
    say(name); say(" delg "); say_dec(GdipDeleteGraphics(g)); end_line();
    say(name); say(" after-g "); say_dec(size_of(stream)); end_line();
    say(name); say(" disp "); say_dec(GdipDisposeImage(mf)); end_line();
    dump(name, stream);
}
void entry(void) {
    __UINTPTR_TYPE__ token = gp_start();
    void *dc;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    dc = GetDC(0);
    run("empty", 4, 0, 0, 7, dc);
    run("fill", 4, 1, 0, 7, dc);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
