#include "gdiplus.h"
#include "gdipdump.h"
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start(); GPOBJ p = named(u"MS PGothic"), pl = new_format(FALSE, 0); int s, i, j, k;
    view(48, 44);
    for (s = 320; s < 400; s += 16) for (k = 4; k < 9; k += 4) { GPOBJ font = NULL; GdipCreateFont(p, part(s, 4), k, PIXELS, &font);
        for (j = -3; j < 4; j++) for (i = 0; i < 32; i += 1) { REAL at[4] = {0, 0, 0, 0}; at[0] = part(320 + i, 5); 
            /* base = y + s*220/4096 : tie at .5 */ at[1] = part(((11 * 1024 + 512 - (s * 220 / 4) % 1024) + j), 10); say_dec(j + 3); say(" "); say_dec(i); one(" u8", s, k, u"\u3042", font, at, pl, 1); }
        GdipDeleteFont(font); }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
