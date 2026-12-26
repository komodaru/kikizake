#include "gdiplus.h"
#include "gdipshow.h"
int _fltused = 0;
static REAL B(float f) { union { float f; REAL r; } u; u.f = f; return u.r; }
void entry(void) {
    DWORD token; GPOBJ fam, font; int al, la, h, y;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = show_start();
    fam = named(u"MS Gothic");
    view(128, 96);
    font = new_font(fam, B(24));
    for (al = 0; al < 2; al++) for (la = 0; la < 2; la++) for (h = 76; h < 85; h++) {
        REAL at[4];
        GPOBJ format = new_format(0, 0);
        int x;
        GdipSetStringFormatAlign(format, al);
        GdipSetStringFormatLineAlign(format, la);
        at[0] = B(4); at[1] = B(2); at[2] = B(80); at[3] = B((float)h);
        one("a", al << 8 | la << 4, h, u"Ag\u6f22 bc\nd e", font, at, format, 4);
        say("r");
        for (y = 0; y < 96; y++) {
            DWORD ink = 0;
            for (x = 0; x < 128; x++) if (pixels[y][x] != 0xffffffffu) ink++;
            if (ink && (y == 0 || 1)) { say(" "); say_dec(y); say(":"); say_dec(ink); }
        }
        end_line();
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
