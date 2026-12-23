#include "gdiplus.h"
#include "gdipdump.h"
static const REAL AT[4] = {0x40a00000, 0x40a00000, 0, 0};
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start(); GPOBJ g = named(u"MS Gothic"), pl = new_format(FALSE, 0); int s, h, m;
    view(112, 64); canvas(ARGB, WHITE);
    for (m = 1; m < 20; m++) { GdipSetPageScale(graphics, part(m, 3)); for (s = 100; s < 260; s += 13) for (h = 1; h < 5; h += 3) { GPOBJ font = NULL; GdipCreateFont(g, part(s, 4), 0, PIXELS, &font); say_dec(m); one(" sc", s, 0, u"ab", font, AT, pl, h); GdipDeleteFont(font); } }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
