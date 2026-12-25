#include "gdiplus.h"
#include "gdipshow.h"

IMPORT DWORD WINAPI GdipMeasureCharacterRanges(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, int count, GPOBJ *regions);
IMPORT DWORD WINAPI GdipSetStringFormatMeasurableCharacterRanges(GPOBJ format, int count, const int *ranges);
IMPORT DWORD WINAPI GdipCreateRegion(GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateMatrix(GPOBJ *made);
IMPORT DWORD WINAPI GdipGetRegionBounds(GPOBJ region, GPOBJ graphics, REAL *bounds);
IMPORT DWORD WINAPI GdipIsEmptyRegion(GPOBJ region, GPOBJ graphics, BOOL *empty);
IMPORT DWORD WINAPI GdipGetRegionScansCount(GPOBJ region, DWORD *count, GPOBJ matrix);
IMPORT DWORD WINAPI GdipGetRegionScans(GPOBJ region, REAL *rects, int *count, GPOBJ matrix);

static GPOBJ gothic, prop, identity;
static GPOBJ regions[6];

static void rect_say(const REAL *r) {
    int i;
    for (i = 0; i < 4; i++) {
        say(" ");
        say_hex(r[i]);
    }
}

/* 一つの場合: ranges を 6 つまで設定して測り、各領域の境と走査の長方形を書く。 */
static void run(const char *name, GPOBJ family, int size, const U16 *text, int length, const REAL *layout, DWORD flags, int align, int lalign, BOOL typo, const int *ranges, int nranges, int nregions) {
    GPOBJ font = NULL, format;
    static REAL scans[64][4];
    DWORD status, count;
    int i, k, got;
    static int auto_ranges[8];
    if (ranges == NULL) {
        int n = 0;
        while (text[n] != 0) {
            n++;
        }
        auto_ranges[0] = 0;
        auto_ranges[1] = n;
        auto_ranges[2] = 0;
        auto_ranges[3] = 2;
        auto_ranges[4] = 2;
        auto_ranges[5] = n - 3;
        auto_ranges[6] = n - 1;
        auto_ranges[7] = 1;
        ranges = auto_ranges;
        nranges = 4;
    }
    format = new_format(typo, flags);
    GdipSetStringFormatAlign(format, align);
    GdipSetStringFormatLineAlign(format, lalign);
    status = GdipSetStringFormatMeasurableCharacterRanges(format, nranges, ranges);
    say(name);
    say(" set=");
    say_status(status);
    GdipCreateFont(family, part(size, 4), 0, PIXELS, &font);
    for (i = 0; i < 6; i++) {
        GdipCreateRegion(&regions[i]);
    }
    status = GdipMeasureCharacterRanges(graphics, text, length, font, layout, format, nregions, regions);
    say(" m=");
    say_status(status);
    end_line();
    for (i = 0; i < nregions && i < 6; i++) {
        REAL bounds[4] = {0, 0, 0, 0};
        GdipGetRegionBounds(regions[i], graphics, bounds);
        say(" ");
        say_dec((DWORD)i);
        rect_say(bounds);
        count = 0;
        GdipGetRegionScansCount(regions[i], &count, identity);
        say(" n=");
        say_dec(count);
        got = 0;
        if (count <= 64) {
            GdipGetRegionScans(regions[i], scans[0], &got, identity);
            for (k = 0; k < got && k < 6; k++) {
                say(" |");
                rect_say(scans[k]);
            }
        }
        end_line();
    }
    GdipDeleteFont(font);
}

static REAL box(int v) { return part(v, 0); }

void entry(void) {
    static REAL wide[4], narrow[4], zero[4], zw[4], frac[4], tall[4];
    static const int one[] = {0, 3}, mid[] = {4, 3}, all[] = {0, 7}, empty[] = {2, 0}, space[] = {3, 1}, past[] = {5, 10}, neg[] = {-1, 3}, backs[] = {4, -2};
    static const int many[] = {0, 1, 1, 1, 2, 3, 0, 7};
    static const int past2[] = {6, 1, 7, 0, 7, 1, 0, 8};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start();
    gothic = named(u"MS Gothic");
    prop = named(u"MS PGothic");
    view(200, HEIGHT);
    canvas(ARGB, WHITE);
    GdipCreateMatrix(&identity);
    wide[0] = box(10); wide[1] = box(20); wide[2] = box(160); wide[3] = box(60);
    narrow[0] = box(10); narrow[1] = box(5); narrow[2] = box(40); narrow[3] = box(90);
    zero[0] = box(10); zero[1] = box(20);
    zw[0] = box(10); zw[1] = box(20); zw[3] = box(60);
    frac[0] = part(165, 4); frac[1] = part(323, 4); frac[2] = part(1601, 4); frac[3] = box(50);
    tall[0] = box(10); tall[1] = box(20); tall[2] = box(160); tall[3] = box(10);

    run("edge", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, past2, 4, 4);
    run("one", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, one, 1, 1);
    run("mid", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, mid, 1, 1);
    run("all", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, all, 1, 1);
    run("empty", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, empty, 1, 1);
    run("space", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, space, 1, 1);
    run("past", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, past, 1, 1);
    run("neg", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, neg, 1, 1);
    run("back", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, backs, 1, 1);
    run("many", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, many, 4, 4);
    run("fewer", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, many, 4, 2);
    run("more", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, one, 1, 3);
    run("noranges", gothic, 256, u"abc def", -1, wide, 0, 0, 0, FALSE, one, 0, 1);
    run("len3", gothic, 256, u"abc def", 3, wide, 0, 0, 0, FALSE, all, 1, 1);
    run("len0", gothic, 256, u"abc def", 0, wide, 0, 0, 0, FALSE, all, 1, 1);
    run("zero", gothic, 256, u"abc def", -1, zero, 0, 0, 0, FALSE, all, 1, 1);
    run("zeronoclip", gothic, 256, u"abc def", -1, zero, NO_CLIP, 0, 0, FALSE, all, 1, 1);
    run("zerow", gothic, 256, u"abc def", -1, zw, 0, 0, 0, FALSE, all, 1, 1);
    run("tall", gothic, 256, u"abc def", -1, tall, 0, 0, 0, FALSE, all, 1, 1);
    run("frac", gothic, 256, u"abc def", -1, frac, 0, 0, 0, FALSE, NULL, 4, 4);
    run("fracodd", gothic, 213, u"abc def", -1, frac, 0, 0, 0, FALSE, NULL, 4, 4);
    run("center", gothic, 213, u"abc def", -1, wide, 0, 1, 1, FALSE, NULL, 4, 4);
    run("far", gothic, 213, u"abc def", -1, wide, 0, 2, 2, FALSE, NULL, 4, 4);
    run("typo", gothic, 213, u"abc def", -1, wide, 0, 0, 0, TRUE, NULL, 4, 4);
    run("prop", prop, 320, u"Wave fit", -1, wide, 0, 0, 0, FALSE, many, 4, 4);
    run("proptypo", prop, 320, u"Wave fit", -1, wide, 0, 0, 0, TRUE, many, 4, 4);
    run("propfrac", prop, 289, u"Wave fit", -1, frac, 0, 1, 0, FALSE, NULL, 4, 4);
    run("wrap", gothic, 256, u"abc def ghij", -1, narrow, 0, 0, 0, FALSE, NULL, 4, 4);
    run("wrapc", gothic, 256, u"abc def ghij", -1, narrow, 0, 1, 1, FALSE, NULL, 4, 4);
    run("wrapprop", prop, 289, u"abc def ghij", -1, narrow, 0, 2, 0, FALSE, NULL, 4, 4);
    run("newline", gothic, 256, u"ab\ncdef", -1, wide, 0, 0, 0, FALSE, NULL, 4, 4);
    run("newlinec", gothic, 213, u"ab\r\ncdefg\n\nh", -1, wide, 0, 1, 0, FALSE, NULL, 4, 4);
    run("trail", gothic, 256, u"ab   ", -1, wide, 0, 0, 0, FALSE, NULL, 4, 4);
    run("trailfar", gothic, 256, u"ab   ", -1, wide, 0, 2, 0, FALSE, NULL, 4, 4);
    run("kanji", gothic, 256, u"\u65e5\u672c ab\u8a9e", -1, wide, 0, 0, 0, FALSE, NULL, 4, 4);
    run("clipped", gothic, 256, u"abc def ghij klm", -1, narrow, 0x2000, 0, 0, FALSE, NULL, 4, 4);
    run("nowrap", gothic, 256, u"abc def ghij klm", -1, narrow, NO_WRAP, 0, 0, FALSE, NULL, 4, 4);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
