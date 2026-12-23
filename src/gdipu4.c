#include "gdiplus.h"
#include "gdipdump.h"
static const U16 *const T[] = {u"  a  ", u"a", u"\u3042", u" \u3042", u"\u3042 a \u3044 ", u"  \u3042b", u"b\u3042", u"\u3042\u3044a a\u3046"};
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start(); GPOBJ p = named(u"MS PGothic"), pl = new_format(FALSE, 0), ty = new_format(TRUE, 0x5000); int s, t, h, k, i;
    view(WIDTH, 72);
    /* A: sizes x styles, laid, hint 1 */
    for (s = 144; s < 640; s += 13) for (k = 4; k <= 8; k += 4) { GPOBJ font = NULL; REAL at[4] = {0x41200000, 0, 0, 0}; at[1] = part(160 + s % 16, 4); GdipCreateFont(p, part(s, 4), k, PIXELS, &font); say_dec(s % 16); one(" A", s, k, T[2], font, at, pl, 1); GdipDeleteFont(font); }
    /* B: x fractions x texts */
    for (k = 4; k <= 8; k += 4) for (h = 1; h < 6; h += 2) for (s = 320; s < 480; s += 77) { GPOBJ font = NULL; GdipCreateFont(p, part(s, 4), k, PIXELS, &font);
        for (i = 0; i < 16; i += 5) for (t = 0; t < 8; t++) { REAL at[4] = {0, 0x41200000, 0, 0}; at[0] = part(160 + i, 4); say_dec(i); say(" "); say_dec(t); one(" B", s, k, T[t], font, at, pl, h); }
        GdipDeleteFont(font); }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
