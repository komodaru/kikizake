#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ graphics, int value);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ graphics, REAL scale);
IMPORT DWORD WINAPI GdipTransformPoints(GPOBJ graphics, int to, int from, REAL *points, int count);
IMPORT DWORD WINAPI GdipCreateFromHWND(void *window, GPOBJ *made);
void entry(void) {
    static const REAL S[8] = {ONE, 0x40200000u, 0x3dcccccdu, 0x3f8ccccdu, 0x3eaaaaabu, 0x42c80001u, 0x40490fdbu,0x3f000000u};
    static const REAL P[6] = {ONE, 0x40400000u, 0x3dcccccdu, 0x4640e6b7u, 0xc2f6e979u, 0x3f7fffffu};
    DWORD u, s, k; GPOBJ image, g[2];
    out = GetStdHandle(STD_OUTPUT_HANDLE); gp_start(); image = new_bitmap(4, 4, PARGB);
    GdipGetImageGraphicsContext(image, &g[0]); GdipCreateFromHWND(NULL, &g[1]);
    for (k = 0; k < 2; k++) for (u = 1; u < 7; u++) for (s = 0; s < 8; s++) {
        REAL p[6]; DWORD i; for (i = 0; i < 6; i++) p[i] = P[i];
        GdipSetPageUnit(g[k], u); GdipSetPageScale(g[k], S[s]);
        say_dec(k); say(" "); say_dec(u); say_words(&S[s], 1); say("="); say_status(GdipTransformPoints(g[k], 2, 0, p, 3)); say_words(p, 6); end_line();
    }
    ExitProcess(42);
}
