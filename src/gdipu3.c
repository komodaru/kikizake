#include "gdiplus.h"
#include "gdipdump.h"
IMPORT DWORD WINAPI GdipSetStringFormatTabStops(GPOBJ f, REAL first, int n, const REAL *t);
static const REAL AT[4] = {0x41240000, 0x41200000, 0, 0};
static const REAL BOX[4] = {0x41240000, 0x41240000, 0x43000000, 0x42800000};
static const REAL TAB[2] = {0x41f00000, 0x42200000};
void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start();
    static const U16 *const T[] = {u"  a  ", u" ", u"i i", u"\u3042 a \u3044 ", u"AVAW", u"\u00a0a\u00a0"};
    static const U16 *const B[] = {u"a\tb", u"a \tb ", u"\ta\t", u"a\t \t\u3042 ", u"\u3042\t"};
    static const DWORD F[] = {0, 0x5000, 0x5800};
    GPOBJ fam[2]; int t, f, h, k, m; 
    fam[0] = named(u"MS Gothic"); fam[1] = named(u"MS PGothic");
    view(WIDTH, 56);
    for (k = 0; k < 2; k++) for (h = 1; h < 6; h++) {
        GPOBJ font = NULL; GdipCreateFont(fam[k], part(20 * 16 + 5, 4), 4, PIXELS, &font);
        for (f = 0; f < 3; f++) for (m = 0; m < 2; m++) {
            GPOBJ fmt = new_format(m, F[f]);
            for (t = 0; t < 6; t++) { say_dec(k); say(" "); say_dec(m); say_dec(t); one(" zero", F[f], 0, T[t], font, AT, fmt, h); }
            GdipDeleteStringFormat(fmt);
        }
        for (f = 0; f < 2; f++) { GPOBJ fmt = new_format(FALSE, f ? 0x800 : 0); GdipSetStringFormatTabStops(fmt, 0, 2, TAB);
            for (t = 0; t < 5; t++) { say_dec(k); say(" "); say_dec(t); one(" tab", f, 0, B[t], font, BOX, fmt, h); }
            GdipDeleteStringFormat(fmt); }
        GdipDeleteFont(font);
    }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
