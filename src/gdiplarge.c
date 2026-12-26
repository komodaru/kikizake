#include "gdiplus.h"
#include "gdipshow.h"
int _fltused = 0;
static REAL B(float f) { union { float f; REAL r; } u; u.f = f; return u.r; }
void entry(void) {
    static const float SIZES[9] = {65, 72, 80, 96, 100, 128, 160, 200, 300};
    DWORD token; GPOBJ fam[2], format; int s, f, hint, c;
    static const U16 *const TEXTS[3] = {u"A", u"g", u"\u6f22"};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = show_start();
    fam[0] = named(u"MS Gothic"); fam[1] = named(u"MS PGothic");
    view(WIDTH, HEIGHT);
    format = new_format(TRUE, NO_CLIP | NO_WRAP);
    for (s = 0; s < 9; s++) for (f = 0; f < 2; f++) for (c = 0; c < 3; c++) for (hint = 0; hint < HINTS; hint++) {
        REAL at[4];
        GPOBJ font = new_font(fam[f], B(SIZES[s]));
        at[0] = B(2); at[1] = B(2 - SIZES[s] / 4); at[2] = 0; at[3] = 0;
        one("t", s << 8 | f << 4 | c, 0, TEXTS[c], font, at, format, hint);
        GdipDeleteFont(font);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
