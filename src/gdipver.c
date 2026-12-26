/* 読み込んだ gdiplus.dll の版を、記号サーバーから同じ物を得るための値で出す。 */
#include "gdiplus.h"
#include "gdiptext.h"
IMPORT void *WINAPI GetModuleHandleA(const char *name);
IMPORT DWORD WINAPI GetModuleFileNameA(void *module, char *path, DWORD size);
void entry(void) {
    DWORD token = gp_start();
    unsigned char *base;
    char path[260];
    DWORD *nt, dir, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    base = GetModuleHandleA("gdiplus.dll");
    GetModuleFileNameA(base, path, 260);
    say(path); end_line();
    nt = (DWORD *)(base + *(DWORD *)(base + 0x3c));
    say_hex(nt[2]); say(" "); say_hex(nt[20]); end_line();
    dir = nt[30 + 12];
    for (i = 0; i < 4; i++) {
        DWORD *d = (DWORD *)(base + dir + i * 28);
        if (d[3] == 2) {
            unsigned char *cv = base + d[5];
            int k;
            for (k = 4; k < 24; k += 4) { say_hex(*(DWORD *)(cv + k)); say(" "); }
            say((char *)(cv + 24)); end_line();
        }
    }
    gp_flush();
    ExitProcess(42);
}
