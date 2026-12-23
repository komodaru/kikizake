#include "gdiplus.h"
#include "gdipdump.h"
static const U16 *const T[] = {u"\u3042b", u"\u3042", u"b\u3042"};
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start(); GPOBJ p = named(u"MS PGothic"), pl = new_format(FALSE, 0); int s, t, i, k;
    view(80, 44);
    for (s = 352; s < 400; s += 8) for (k = 4; k < 9; k += 4) { GPOBJ font = NULL; GdipCreateFont(p, part(s, 4), k, PIXELS, &font);
        for (i = 0; i < 64; i += 2) for (t = 0; t < 3; t++) { REAL at[4] = {0, 0, 0, 0}; at[0] = part(640 + i, 6); at[1] = part(160 + i * 7 % 16, 4); say_dec(i); say(" "); say_dec(t); one(" u8", s, k, T[t], font, at, pl, 1); }
        GdipDeleteFont(font); }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
