#include "gdiplus.h"
#include "gdipshow.h"

IMPORT DWORD WINAPI GdipMeasureCharacterRanges(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, int count, GPOBJ *regions);
IMPORT DWORD WINAPI GdipSetStringFormatMeasurableCharacterRanges(GPOBJ format, int count, const int *ranges);
IMPORT DWORD WINAPI GdipDeleteRegion(GPOBJ region);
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

static void probe(GPOBJ family, int size, int la, int ha, int kx, int ky, int hk, const U16 *text, int count) {
    REAL layout[4], bounds[4] = {0, 0, 0, 0};
    GPOBJ font = NULL, format, region;
    int range[2] = {0, 0};
    DWORD status;
    range[1] = count;
    layout[0] = part(160 + kx, 4);
    layout[1] = part(320 + ky, 4);
    layout[2] = part(2400, 4);
    layout[3] = part(960 + hk, 4);
    format = new_format(FALSE, 0);
    GdipSetStringFormatAlign(format, ha);
    GdipSetStringFormatLineAlign(format, la);
    GdipSetStringFormatMeasurableCharacterRanges(format, 1, range);
    GdipCreateFont(family, part(size, 4), 0, PIXELS, &font);
    GdipCreateRegion(&region);
    status = GdipMeasureCharacterRanges(graphics, text, -1, font, layout, format, 1, &region);
    GdipGetRegionBounds(region, graphics, bounds);
    say_dec((DWORD)size);
    say(" ");
    say_dec((DWORD)(family == gothic));
    say(" ");
    say_dec((DWORD)la);
    say(" ");
    say_dec((DWORD)ha);
    say(" ");
    say_dec((DWORD)kx);
    say(" ");
    say_dec((DWORD)ky);
    say(" ");
    say_dec((DWORD)hk);
    say(" ");
    say_status(status);
    rect_say(bounds);
    end_line();
    GdipDeleteRegion(region);
    GdipDeleteFont(font);
}

static void each(const char *name, GPOBJ family, const U16 *text, int n, const REAL *layout, DWORD flags, int align) {
    GPOBJ font = NULL, format, region;
    int i, j;
    GdipCreateFont(family, part(256, 4), 0, PIXELS, &font);
    for (i = 0; i < n; i++) {
        for (j = 0; j < 2; j++) {
            REAL bounds[4] = {0, 0, 0, 0};
            int range[2];
            DWORD status;
            range[0] = i;
            range[1] = 1;
            format = new_format(FALSE, flags | (j ? NO_CLIP : 0));
            GdipSetStringFormatAlign(format, align);
            GdipSetStringFormatMeasurableCharacterRanges(format, 1, range);
            GdipCreateRegion(&region);
            status = GdipMeasureCharacterRanges(graphics, text, -1, font, layout, format, 1, &region);
            GdipGetRegionBounds(region, graphics, bounds);
            say(name);
            say(" ");
            say_dec((DWORD)i);
            say(" ");
            say_dec((DWORD)j);
            say(" ");
            say_status(status);
            rect_say(bounds);
            end_line();
            GdipDeleteRegion(region);
        }
    }
    GdipDeleteFont(font);
}

void entry(void) {
    static REAL wide[4], narrow[4], exact[4];
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start();
    gothic = named(u"MS Gothic");
    prop = named(u"MS PGothic");
    view(200, HEIGHT);
    canvas(ARGB, WHITE);
    wide[0] = part(10, 0); wide[1] = part(20, 0); wide[2] = part(160, 0); wide[3] = part(60, 0);
    narrow[0] = part(10, 0); narrow[1] = part(5, 0); narrow[2] = part(40, 0); narrow[3] = part(90, 0);
    exact[0] = part(10, 0); exact[1] = part(5, 0); exact[2] = part(30, 0); exact[3] = part(90, 0);
    each("trail", gothic, u"ab   ", 5, wide, 0, 0);
    each("trailsp", gothic, u"ab   c", 6, wide, 0, 0);
    each("trailfar", gothic, u"ab   ", 5, wide, 0, 2);
    each("trailmeasure", gothic, u"ab   ", 5, wide, 0x800, 0);
    each("crlf", gothic, u"ab \r\ncd\n", 8, wide, 0, 0);
    each("wrap", gothic, u"abc def ghij", 12, narrow, 0, 0);
    each("wraplong", gothic, u"abcdefghij", 10, exact, 0, 0);
    each("tab", gothic, u"a\tb", 3, wide, 0, 0);
    each("prop", prop, u"Wave fit.", 9, wide, 0, 0);
    each("kana", gothic, u"\u3042a \u4e9c\u3002", 5, wide, 0, 1);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
