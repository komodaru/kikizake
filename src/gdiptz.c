#include "gdiplus.h"
#include "gdipshow.h"
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
int _fltused = 0;
static REAL B(float f) { union { float f; REAL r; } u; u.f = f; return u.r; }
static GPOBJ typographic, plain;
void entry(void) {
    static const float SCALES[4] = {2.0f, 3.0f, 1.5f, 0.5f};
    static const float EMS[3] = {12, 16, 23};
    DWORD token; GPOBJ fam[3]; int s, f, e, hint, fmt;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = show_start();
    fam[0] = named(u"MS Gothic"); fam[1] = named(u"MS PGothic"); fam[2] = named(u"Arial");
    typographic = new_format(TRUE, NO_CLIP | NO_WRAP);
    plain = new_format(FALSE, 0);
    view(128, 96);
    for (s = 0; s < 4; s++) for (f = 0; f < 3; f++) for (e = 0; e < 3; e++) for (fmt = 0; fmt < 2; fmt++) for (hint = 0; hint < HINTS; hint++) {
        float k = SCALES[s], em = EMS[e] * (k >= 3 ? 0.5f : 1.0f);
        REAL at[4], big[4];
        GPOBJ small = new_font(fam[f], B(em)), large = new_font(fam[f], B(em * k));
        GPOBJ format = fmt ? typographic : plain;
        DWORD key = s << 16 | f << 12 | e << 8 | fmt << 4 | hint;
        at[0] = B(4); at[1] = B(3); at[2] = 0; at[3] = 0;
        big[0] = B(4 * k); big[1] = B(3 * k); big[2] = 0; big[3] = 0;
        GdipResetWorldTransform(graphics);
        GdipScaleWorldTransform(graphics, B(k), B(k), 0);
        one("a", key, 0, u"Ag\u6f22", small, at, format, hint);
        GdipResetWorldTransform(graphics);
        one("b", key, 0, u"Ag\u6f22", large, big, format, hint);
        GdipDeleteFont(small); GdipDeleteFont(large);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
