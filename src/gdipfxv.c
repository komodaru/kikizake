/* 読み込んだ gdiplus.dll の版を見る。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT void *WINAPI GetModuleHandleA(const char *name);
void entry(void) {
    DWORD token = gp_start(); unsigned char *b = GetModuleHandleA("gdiplus.dll"), *nt;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    nt = b + *(DWORD *)(b + 0x3c);
    say("stamp "); say_hex(*(DWORD *)(nt + 8)); say(" size "); say_hex(*(DWORD *)(nt + 0x50)); end_line();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
