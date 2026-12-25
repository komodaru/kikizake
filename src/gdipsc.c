/* 倍率を掛けた描く先 (GdipSetPageScale) の GdipDrawString。gasp と形の大きさ、基線の丸めを測る。 */
#include "gdiplus.h"
#include "gdipshow.h"

static GPOBJ gothic, plain;

/* 1/16 画素の大きさ `size` の字を、長さの単位で (5, 5 + ky / 16) から描く。倍率は m / 8。 */
static void draw(int m, const U16 *text, int size, int ky, int hint) {
    REAL at[4] = {0, 0, 0, 0};
    GPOBJ font = NULL;
    at[0] = part(80, 4);
    at[1] = part(80 + ky, 4);
    GdipCreateFont(gothic, part(size, 4), 0, PIXELS, &font);
    say_dec((DWORD)m);
    say(" ");
    say_dec((DWORD)ky);
    say(" ");
    one("s", (DWORD)size, 0, text, font, at, plain, hint);
    GdipDeleteFont(font);
}

/* 大きさと倍率の組。gasp の境と、形の大きさがちょうど .5 になる組を含む。 */
static void shapes(void) {
    static const int scales[] = {2, 4, 5, 8, 11, 12};
    int i, size;
    for (i = 0; i < 6; i++) {
        GdipSetPageScale(graphics, part(scales[i], 3));
        for (size = 14 * 16; size <= 44 * 16; size += 48) {
            if (size * scales[i] <= 64 * 128) {
                draw(scales[i], u"\u4e00I", size, 0, 1);
                draw(scales[i], u"\u4e00I", size, 0, 3);
                draw(scales[i], u"\u4e00I", size, 0, 4);
            }
        }
        draw(scales[i], u"\u4e00I", 20 * 16, 0, 3);
        draw(scales[i], u"\u4e00I", 41 * 16, 0, 1);
    }
}

/* 基線がちょうど画素 (4 は 1/4 画素) の半分になる位置と、その前後。 */
static void baselines(void) {
    static const int sizes[] = {197, 217, 254, 256};
    int m, i, ky;
    for (m = 9; m <= 13; m++) {
        GdipSetPageScale(graphics, part(m, 3));
        for (i = 0; i < 4; i++) {
            for (ky = 0; ky <= 12; ky += 4) {
                draw(m, u"ab", sizes[i], ky, 1);
                draw(m, u"ab", sizes[i], ky, 3);
                draw(m, u"ab", sizes[i], ky, 4);
            }
        }
    }
}

void entry(void) {
    DWORD token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = show_start();
    gothic = named(u"MS Gothic");
    plain = new_format(FALSE, 0);
    view(200, HEIGHT);
    canvas(ARGB, WHITE);
    shapes();
    baselines();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
