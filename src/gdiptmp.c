#include "gdiplus.h"
#include "gdipshow.h"
int _fltused = 0;
static REAL B(float f) { union { float f; REAL r; } u; u.f = f; return u.r; }
void entry(void) {
    DWORD token; GPOBJ fam, font; int al, la, h;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = show_start();
    fam = named(u"MS Gothic");
    view(128, 96);
    font = new_font(fam, B(24));
    for (h = 76; h <= 78; h++) {
        REAL at[4];
        GPOBJ format = new_format(0, 0);
        GdipSetStringFormatLineAlign(format, 1);
        at[0] = B(4); at[1] = B(2); at[2] = B(80); at[3] = B((float)h);
        one("c", h, 0, u"Ag\u6f22 bc\nd e", font, at, format, 4);
    }
    al = 0; la = 0;
    for (h = 0; h <= 24; h++) {
        REAL at[4];
        GPOBJ format = new_format(0, 0);
        at[0] = B(4); at[1] = B(2 + h / 8.0f); at[2] = B(80); at[3] = B(0);
        one("y", h, 0, u"Ag\u6f22 bc\nd e", font, at, format, 4);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
