#include "gdiplus.h"
#include "gdipshow.h"
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
int _fltused = 0;
static REAL B(float f) { union { float f; REAL r; } u; u.f = f; return u.r; }
static GPOBJ typographic, plain;
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ g, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, REAL *out_rect, int *fitted, int *lines);
static void measured(const char *n, DWORD key, const U16 *t, GPOBJ font, const REAL *at, GPOBJ format) {
    REAL box[4] = {0, 0, 0, 0}; int fitted = 0, lines = 0, i;
    DWORD st = GdipMeasureString(graphics, t, -1, font, at, format, box, &fitted, &lines);
    say(n); say(" "); say_hex(key); say(" "); say_status(st);
    for (i = 0; i < 4; i++) { say(" "); say_hex(box[i]); }
    say(" "); say_hex(fitted); say(" "); say_hex(lines); end_line();
}
void entry(void) {
    static const float SCALES[4] = {2.0f, 3.0f, 1.5f, 0.5f};
    static const float EMS[2] = {12, 17};
    static const float BOXES[4][2] = {{0, 0}, {40, 40}, {100, 14}, {30, 100}};
    static const float SHIFTS[3][2] = {{0, 0}, {2, 4}, {-2, -4}};
    DWORD token; GPOBJ fam[3]; int s, f, e, b, al, t, fmt;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = show_start();
    fam[0] = named(u"MS Gothic"); fam[1] = named(u"MS PGothic"); fam[2] = named(u"Arial");
    view(128, 96);
    for (s = 0; s < 4; s++) for (f = 0; f < 3; f++) for (e = 0; e < 2; e++) for (b = 0; b < 4; b++) for (al = 0; al < 3; al++) for (fmt = 0; fmt < 2; fmt++) {
        float k = SCALES[s], em = EMS[e] * (k >= 3 ? 0.5f : 1.0f);
        float sx, sy, div = k >= 3 ? 0.5f : 1.0f;
        REAL at[4], big[4];
        GPOBJ small = new_font(fam[f], B(em)), large = new_font(fam[f], B(em * k));
        GPOBJ format = new_format(fmt, 0);
        DWORD key = s << 20 | f << 16 | e << 12 | b << 8 | al << 4 | fmt;
        t = (b + al) % 3;
        sx = SHIFTS[t][0]; sy = SHIFTS[t][1];
        GdipSetStringFormatAlign(format, al); GdipSetStringFormatLineAlign(format, al);
        at[0] = B(4 * div); at[1] = B(3 * div); at[2] = B(BOXES[b][0] * div); at[3] = B(BOXES[b][1] * div);
        big[0] = B(4 * div * k + sx * k); big[1] = B(3 * div * k + sy * k); big[2] = B(BOXES[b][0] * div * k); big[3] = B(BOXES[b][1] * div * k);
        GdipResetWorldTransform(graphics);
        GdipTranslateWorldTransform(graphics, B(sx), B(sy), 0);
        GdipScaleWorldTransform(graphics, B(k), B(k), 0);
        /* 移動は拡大の後に掛かる */
        one("a", key, 0, u"Ag\u6f22 bc\nd e", small, at, format, 4);
        measured("m", key, u"Ag\u6f22 bc\nd e", small, at, format);
        GdipResetWorldTransform(graphics);
        big[0] = B(4 * div * k + sx); big[1] = B(3 * div * k + sy);
        one("b", key, 0, u"Ag\u6f22 bc\nd e", large, big, format, 4);
        measured("n", key, u"Ag\u6f22 bc\nd e", large, big, format);
        GdipDeleteFont(small); GdipDeleteFont(large);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
