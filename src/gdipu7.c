#include "gdiplus.h"
#include "gdipcen.h"
static const REAL AT[4] = {0x41200000, 0x41200000, 0, 0};
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start(); GPOBJ p = named(u"MS PGothic"), pl = new_format(FALSE, 0); int s, t, h;
    static const U16 *const T[] = {u"a", u" a", u"  a", u"   a", u"     a"};
    view(110, 56);
    for (s = 416; s < 640; s += 1) for (h = 3; h < 6; h += 2) { GPOBJ font = NULL; GdipCreateFont(p, part(s, 4), 0, PIXELS, &font);
        for (t = 0; t < 5; t++) one("lead", s, t, T[t], font, AT, pl, h); GdipDeleteFont(font); }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
