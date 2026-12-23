#include "gdiplus.h"
#include "gdipdump.h"
static const REAL AT[4] = {0x41200000, 0x41200000, 0, 0};
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start(); GPOBJ g = named(u"MS Gothic"), p = named(u"MS PGothic"), pl = new_format(FALSE, 0); int s, h, t;
    static const U16 *const T[] = {u"a", u" a", u"  a", u"   a", u"    a", u"  ab", u" b", u"  AV i"};
    view(64, 32);
    for (s = 40; s < 160; s += 3) for (h = 1; h < 6; h++) { GPOBJ font = NULL; GdipCreateFont(g, part(s, 4), 0, PIXELS, &font); one("small", s, 0, u"ab", font, AT, pl, h); GdipDeleteFont(font);
        GdipCreateFont(p, part(s, 4), 0, PIXELS, &font); one("smallp", s, 0, u"\u3042b", font, AT, pl, h); GdipDeleteFont(font); }
    view(160, 56);
    for (s = 160; s < 640; s += 21) for (h = 3; h < 6; h += 2) { GPOBJ font = NULL; GdipCreateFont(p, part(s, 4), 0, PIXELS, &font);
        for (t = 0; t < 8; t++) one("lead", s, t, T[t], font, AT, pl, h); GdipDeleteFont(font); }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
