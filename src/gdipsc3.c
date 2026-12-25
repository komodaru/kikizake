#include "gdiplus.h"
#include "gdipshow.h"

static GPOBJ gothic, plain;

static void draw(int m, int size, int ky, int hint) {
    REAL at[4] = {0, 0, 0, 0};
    GPOBJ font = NULL;
    at[0] = part(80, 4);
    at[1] = part(80 + ky, 4);
    GdipCreateFont(gothic, part(size, 4), 0, PIXELS, &font);
    say_dec((DWORD)m);
    say(" ");
    say_dec((DWORD)ky);
    say(" ");
    say_dec(0);
    say(" ");
    one("s", (DWORD)size, 0, u"ab", font, at, plain, hint);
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
    for (m = 9; m <= 16; m++) {
        static const int sizes[] = {126, 217, 243, 256};
        int i;
        GdipSetPageScale(graphics, part(m, 3));
        for (i = 0; i < 4; i++) {
            for (k = 0; k < 32; k++) {
                draw(m, sizes[i], k, 1);
                draw(m, sizes[i], k, 4);
            }
        }
    }
    (void)size;
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
