#include "gdiplus.h"
#include "gdipshow.h"
int _fltused = 0;
static REAL B(float f) { union { float f; REAL r; } u; u.f = f; return u.r; }
void entry(void) {
    DWORD token; GPOBJ fam, font; int h;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = show_start();
    fam = named(u"MS Gothic");
    view(128, 96);
    font = new_font(fam, B(24));
    {
    int t, la, e;
    static const float EMS[2] = {24, 17};
    for (e = 0; e < 2; e++) for (t = 0; t < 2; t++) {
        const U16 *text = t ? u"Ag\u6f22" : u"Ag\u6f22 bc\nd e";
        GPOBJ f = new_font(fam, B(EMS[e]));
        DWORD base = e << 20 | t << 16;
        for (h = 0; h <= 1024; h++) {
            REAL at[4];
            GPOBJ format = new_format(0, 0x4000);
            at[0] = B(4); at[1] = B(-40 + h / 16.0f); at[2] = B(100); at[3] = B(0);
            one("y", base | h, 0, text, f, at, format, 4);
        }
        for (la = 1; la <= 2; la++) for (h = 1; h <= 80; h++) {
            REAL at[4];
            GPOBJ format = new_format(0, 0x4000);
            GdipSetStringFormatLineAlign(format, la);
            at[0] = B(4); at[1] = B(la == 1 ? 2.0f : 2.0f - 30.0f); at[2] = B(100); at[3] = B(h * 0.75f + (la == 2 ? 30.0f : 0.0f) + 20.0f * e - 10.0f * e);
            one("c", base | la << 8 | h, 0, text, f, at, format, 4);
        }
    }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
