#include "gdiplus.h"
#include "gdipcen.h"
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start(); GPOBJ f[2], pl = new_format(FALSE, 0); int s, i, j, k, g;
    f[0] = named(u"MS Gothic"); f[1] = named(u"MS PGothic");
    view(56, 48);
    for (g = 0; g < 2; g++) for (s = 16; s < 41; s += 4) for (k = 4; k < 9; k += 4) { GPOBJ font = NULL; GdipCreateFont(f[g], part(s, 0), k, PIXELS, &font);
        for (j = -4; j < 5; j += 1) for (i = 0; i < 16; i += 1) { REAL at[4] = {0, 0, 0, 0}; at[0] = part(320 + i * 2 + 1, 5); 
            at[1] = part(10 * 4096 + j, 12); say_dec(g); say(" "); say_dec(j + 4); say(" "); say_dec(i); one(" u9", s, k, u"\u3042", font, at, pl, 1); }
        GdipDeleteFont(font); }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
