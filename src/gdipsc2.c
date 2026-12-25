#include "gdiplus.h"
#include "gdipshow.h"

static GPOBJ gothic, plain;

static void draw(int m, int size, int ky, int kx, int hint) {
    REAL at[4] = {0, 0, 0, 0};
    GPOBJ font = NULL;
    at[0] = part(80 + kx, 4);
    at[1] = part(80 + ky, 4);
    GdipCreateFont(gothic, part(size, 4), 0, PIXELS, &font);
    say_dec((DWORD)m);
    say(" ");
    say_dec((DWORD)ky);
    say(" ");
    say_dec((DWORD)kx);
    say(" ");
    one("s", (DWORD)size, 0, u"\u4e00I", font, at, plain, hint);
    GdipDeleteFont(font);
}

void entry(void) {
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start();
    int m, k, size;
    gothic = named(u"MS Gothic");
    plain = new_format(FALSE, 0);
    view(200, HEIGHT);
    canvas(ARGB, WHITE);
    for (m = 2; m <= 24; m++) {
        GdipSetPageScale(graphics, part(m, 3));
        for (size = 14 * 16; size <= 44 * 16; size += 24) {
            draw(m, size, 0, 0, 1);
            draw(m, size, 0, 0, 3);
            draw(m, size, 0, 0, 4);
        }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
