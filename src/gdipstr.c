/*
 * GDI+ の GdipDrawString: 字の形・濃さ・位置を、文字の滑らかさ・大きさ・書体・色・置き方の組で描いた画素。
 *
 * 一つの場合は一行: 名前、状態、背景と違う画素の範囲 (左 上 右 下)、範囲の画素のハッシュ。SHOWN を定めて作ると、続けて画素も書く。
 */
#include "gdiplus.h"
#include "gdiptext.h"
#include "drawfont.h"

IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ brush);
IMPORT DWORD WINAPI GdipSetCompositingQuality(GPOBJ graphics, int quality);
IMPORT DWORD WINAPI GdipSetTextContrast(GPOBJ graphics, DWORD value);
IMPORT DWORD WINAPI GdipGetTextContrast(GPOBJ graphics, DWORD *value);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);

#define WIDTH 240
#define HEIGHT 96
#define WHITE 0xffffffffu
#define BLACK 0xff000000u
#define NO_WRAP 0x1000u
#define NO_CLIP 0x4000u
/* いつも行に割り付ける (Windows の内部の旗)。 */
#define ALWAYS_LAID 0x40000000u
#define HINTS 6

static DWORD pixels[HEIGHT][WIDTH];
static int shown_too=1;
static GPOBJ graphics, black, typographic, plain;

/* 並び `format` の絵を描く先にし、画素を全て `back` にする。 */
static void canvas(DWORD format, DWORD back) {
    static DWORD shown;
    static GPOBJ image;
    int x;
    int y;
    for (y = 0; y < HEIGHT; y++) {
        for (x = 0; x < WIDTH; x++) {
            pixels[y][x] = back;
        }
    }
    if (shown == format) {
        return;
    }
    shown = format;
    if (graphics != NULL) {
        GdipDeleteGraphics(graphics);
        GdipDisposeImage(image);
    }
    GdipCreateBitmapFromScan0(WIDTH, HEIGHT, WIDTH * 4, format, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &graphics);
    GdipSetPageUnit(graphics, PIXELS);
}

/* 描いた状態と、`back` と違う画素の範囲と中身。 */
static void tell(DWORD status, DWORD back) {
    int left = WIDTH;
    int right = 0;
    int top = HEIGHT;
    int bottom = 0;
    DWORD hash = 0x811c9dc5u;
    int x;
    int y;
    for (y = 0; y < HEIGHT; y++) {
        for (x = 0; x < WIDTH; x++) {
            if (pixels[y][x] != back) {
                left = x < left ? x : left;
                right = x >= right ? x + 1 : right;
                top = y < top ? y : top;
                bottom = y + 1;
            }
        }
    }
    say("=");
    /* Windows は、中の表を初めて作るか広げるときだけ、最後のエラーを 0 にする。いつ広げるかは答えでないので見ない。 */
    SetLastError(MARK);
    say_status(status);
    if (right == 0) {
        end_line();
        return;
    }
    for (y = top; y < bottom; y++) {
        for (x = left; x < right; x++) {
            hash = (hash ^ pixels[y][x]) * 0x01000193u;
            hash ^= hash >> 15;
        }
    }
    say(" ");
    say_dec((DWORD)left);
    say(" ");
    say_dec((DWORD)top);
    say(" ");
    say_dec((DWORD)right);
    say(" ");
    say_dec((DWORD)bottom);
    say(" ");
    say_hex(hash);
    end_line();
    if (shown_too) for (y = top; y < bottom; y++) {
        say("|");
        for (x = left; x < right; x++) {
            DWORD p = pixels[y][x]; char t[3]; static const char D[]="0123456789abcdef";
            t[2]=0;
            if (p == back) { say("."); continue; }
            if (p == BLACK) { say("#"); continue; }
            if (p >> 24 == 255 && (p & 255) == (p >> 8 & 255) && (p & 255) == (p >> 16 & 255)) { t[0]=D[p>>4&15]; t[1]=D[p&15]; say(t); continue; }
            say("("); say_hex(p); say(")");
        }
        end_line();
    }
}

/* 白い絵に黒で描いた答え。 */
static void one(const char *name, DWORD major, DWORD minor, const U16 *text, GPOBJ font, const REAL *rect, GPOBJ format, int hint) {
    DWORD status;
    canvas(ARGB, WHITE);
    GdipSetTextRenderingHint(graphics, hint);
    status = GdipDrawString(graphics, text, -1, font, rect, format, black);
    say(name);
    say(" ");
    say_dec(major);
    say(" ");
    say_dec(minor);
    say(" ");
    say_dec((DWORD)hint);
    tell(status, WHITE);
}

static GPOBJ new_font(GPOBJ family, REAL size) {
    GPOBJ font = NULL;
    GdipCreateFont(family, size, 0, PIXELS, &font);
    return font;
}

static GPOBJ named(const U16 *name) {
    GPOBJ family = NULL;
    GdipCreateFontFamilyFromName(name, NULL, &family);
    return family;
}

/* 大きさと文章と滑らかさの組。 */
static void sizes(GPOBJ gothic, GPOBJ proportional) {
    /* 1/16 画素の大きさ。 */
    static const int SIZE[] = {9 * 16, 12 * 16, 13 * 16 + 5, 16 * 16, 20 * 16, 21 * 16, 22 * 16, 23 * 16, 24 * 16, 28 * 16 + 3, 32 * 16, 48 * 16, 64 * 16};
    static const U16 *const TEXT[] = {u"Ag(1j)", u"A b", u"\u3042\u30a2\uff71\u6f22", u"\u6f22a\u3001g"};
    static const REAL AT[4] = {0x41200000, 0x41200000, 0, 0};
    DWORD size;
    DWORD text;
    int hint;
    for (size = 0; size < sizeof SIZE / sizeof SIZE[0]; size++) {
        GPOBJ first = new_font(gothic, part(SIZE[size], 4));
        GPOBJ second = new_font(proportional, part(SIZE[size], 4));
        for (text = 0; text < 4; text++) {
            for (hint = 0; hint < HINTS; hint++) {
                one("mono", size, text, TEXT[text], first, AT, plain, hint);
                one("prop", size, text, TEXT[text], second, AT, plain, hint);
                if (text > 1) {
                    one("tight", size, text, TEXT[text], first, AT, typographic, hint);
                }
            }
        }
        GdipDeleteFont(first);
        GdipDeleteFont(second);
    }
}

/* 始まりの端数。 */
static void places(GPOBJ gothic) {
    GPOBJ font = new_font(gothic, part(24, 0));
    int across;
    int hint;
    for (across = 0; across < 32; across++) {
        REAL at[4];
        at[0] = part(320 + across, 5);
        at[1] = part(320 + (across * 11) % 32, 5);
        at[2] = 0;
        at[3] = 0;
        for (hint = 1; hint < HINTS; hint++) {
            one("at", (DWORD)across, 0, u"Ag", font, at, plain, hint);
            one("at", (DWORD)across, 1, u"\u6f22A", font, at, plain, hint);
        }
    }
    GdipDeleteFont(font);
}

/* 行と、長方形の中の置き方。 */
static void lines(GPOBJ gothic) {
    static const U16 *const TEXT[] = {u"ab\ncde\n\nf", u"ab cd ef", u"\u3042\u3044 \u3046\u3048a", u"a&bc\td"};
    static const REAL RECT[][4] = {
        {0x41200000, 0x41200000, 0, 0}, {0x41200000, 0x41200000, 0x42480000, 0x42480000}, {0x41240000, 0x41240000, 0x42100000, 0x41e40000}, {0x42f00000, 0x42400000, 0, 0},
    };
    static const DWORD FLAGS[] = {0, NO_CLIP, NO_WRAP, NO_WRAP | NO_CLIP, ALWAYS_LAID};
    GPOBJ font = new_font(gothic, part(16, 0));
    DWORD flags;
    DWORD align;
    DWORD text;
    DWORD rect;
    int hint;
    for (flags = 0; flags < 5; flags++) {
        for (align = 0; align < 9; align++) {
            GPOBJ format = new_format(FALSE, FLAGS[flags]);
            GdipSetStringFormatAlign(format, align % 3);
            GdipSetStringFormatLineAlign(format, align / 3);
            GdipSetStringFormatHotkeyPrefix(format, 2);
            GdipSetStringFormatTrimming(format, 0);
            for (text = 0; text < 4; text++) {
                for (rect = 0; rect < 4; rect++) {
                    for (hint = 1; hint < 6; hint += 3) {
                        one("line", flags * 10 + align, text * 10 + rect, TEXT[text], font, RECT[rect], format, hint);
                    }
                }
            }
            GdipDeleteStringFormat(format);
        }
    }
    GdipDeleteFont(font);
}

/* 色と、絵の色の並びと、コントラスト。 */
static void colors(GPOBJ gothic, GPOBJ drawn) {
    static const DWORD INK[] = {0xff000000, 0xffffffff, 0xffff0000, 0xff808080, 0xff2060a0, 0x80000000, 0x80ffffff, 0x40ff8020, 0x00ff8020};
    static const DWORD BACK[] = {0xffffffff, 0xff000000, 0xff4080c0, 0x00000000, 0x80204060, 0x00ffffff};
    static const DWORD LAYOUT[] = {ARGB, RGB32, PARGB};
    static const REAL AT[4] = {0x41200000, 0x41200000, 0, 0};
    GPOBJ font = new_font(gothic, part(24, 0));
    GPOBJ small = new_font(gothic, part(16, 0));
    GPOBJ shapes = new_font(drawn, part(64, 0));
    DWORD ink;
    DWORD back;
    DWORD layout;
    DWORD contrast;
    int hint;
    shown_too=0;
    for (ink = 0; ink < sizeof INK / sizeof INK[0]; ink++) {
        GPOBJ brush = NULL;
        GdipCreateSolidFill(INK[ink], &brush);
        for (back = 0; back < sizeof BACK / sizeof BACK[0]; back++) {
            for (layout = 0; layout < 3; layout++) {
                for (hint = 1; hint < HINTS; hint += 2) {
                    DWORD which;
                    for (which = 0; which < 3; which++) {
                        DWORD status;
                        canvas(LAYOUT[layout], BACK[back]);
                        GdipSetTextRenderingHint(graphics, hint);
                        status = GdipDrawString(graphics, which == 2 ? u"FG" : u"\u6f22g", -1, which == 0 ? font : which == 1 ? small : shapes, AT, typographic, brush);
                        say("color ");
                        say_dec(ink);
                        say(" ");
                        say_dec(back);
                        say(" ");
                        say_dec(layout);
                        say(" ");
                        say_dec(which);
                        say(" ");
                        say_dec((DWORD)hint);
                        tell(status, BACK[back]);
                    }
                }
            }
        }
        GdipDeleteBrush(brush);
    }
    shown_too=1;canvas(ARGB, WHITE);
    for (contrast = 0; contrast < 15; contrast++) {
        DWORD held = UNSET;
        DWORD status = GdipSetTextContrast(graphics, contrast);
        say("contrast ");
        say_dec(contrast);
        say(" ");
        say_dec(status);
        say(" ");
        say_dec(GdipGetTextContrast(graphics, &held));
        say(" ");
        say_hex(held);
        end_line();
        one("contrast", contrast, 0, u"FG", shapes, AT, typographic, 3);
        one("contrast", contrast, 1, u"FG", shapes, AT, typographic, 5);
    }
    GdipSetTextContrast(graphics, 4);
    for (contrast = 0; contrast < 5; contrast++) {
        GdipSetCompositingQuality(graphics, (int)contrast);
        for (hint = 1; hint < HINTS; hint += 2) {
            one("quality", contrast, 0, u"\u6f22g", font, AT, typographic, hint);
        }
    }
    GdipSetCompositingQuality(graphics, 0);
    GdipDeleteFont(font);
    GdipDeleteFont(small);
    GdipDeleteFont(shapes);
}

/* 長さの単位と倍率。 */
static void units(GPOBJ gothic) {
    static const REAL AT[4] = {0x40a00000, 0x40a00000, 0, 0};
    static const REAL SCALE[] = {ONE, 0x3f400000, 0x40000000};
    GPOBJ font = NULL;
    int unit;
    DWORD scale;
    int hint;
    for (unit = 0; unit < 7; unit++) {
        if (unit == 1) {
            continue;
        }
        GdipCreateFont(gothic, unit == 4 ? part(1, 2) : part(unit == 5 ? 80 : 14, 0), 0, unit, &font);
        for (scale = 0; scale < 3; scale++) {
            canvas(ARGB, WHITE);
            GdipSetPageScale(graphics, SCALE[scale]);
            for (hint = 1; hint < HINTS; hint += 3) {
                GdipSetPageUnit(graphics, PIXELS);
                one("unit", (DWORD)unit, scale, u"Ag\u6f22", font, AT, plain, hint);
                GdipSetPageUnit(graphics, 3);
                one("point", (DWORD)unit, scale, u"Ag\u6f22", font, AT, plain, hint);
            }
        }
        GdipSetPageScale(graphics, ONE);
        GdipSetPageUnit(graphics, PIXELS);
        GdipDeleteFont(font);
    }
}

/* 引数の誤り。 */
static void refusals(GPOBJ gothic) {
    static const REAL AT[4] = {0x41200000, 0x41200000, 0, 0};
    GPOBJ font = new_font(gothic, part(16, 0));
    DWORD held = 0;
    canvas(ARGB, WHITE);
    GdipSetTextRenderingHint(graphics, 1);
    say("graphics");
    tell(GdipDrawString(NULL, u"a", -1, font, AT, NULL, black), WHITE);
    say("text");
    tell(GdipDrawString(graphics, NULL, -1, font, AT, NULL, black), WHITE);
    say("font");
    tell(GdipDrawString(graphics, u"a", -1, NULL, AT, NULL, black), WHITE);
    say("rect");
    tell(GdipDrawString(graphics, u"a", -1, font, NULL, NULL, black), WHITE);
    say("brush");
    tell(GdipDrawString(graphics, u"a", -1, font, AT, NULL, NULL), WHITE);
    say("nobrush");
    tell(GdipDrawString(graphics, u"", -1, font, AT, NULL, NULL), WHITE);
    say("empty");
    tell(GdipDrawString(graphics, u"", -1, font, AT, NULL, black), WHITE);
    say("none");
    tell(GdipDrawString(graphics, u"abc", 0, font, AT, NULL, black), WHITE);
    say("negative");
    tell(GdipDrawString(graphics, u"abc", -2, font, AT, NULL, black), WHITE);
    say("two");
    tell(GdipDrawString(graphics, u"abc", 2, font, AT, NULL, black), WHITE);
    canvas(ARGB, WHITE);
    say("stop");
    tell(GdipDrawString(graphics, u"ab\0c", 4, font, AT, NULL, black), WHITE);
    refused("set", GdipSetTextContrast(NULL, 4));
    refused("get", GdipGetTextContrast(NULL, &held));
    refused("out", GdipGetTextContrast(graphics, NULL));
    GdipDeleteFont(font);
}

void entry(void) {
    DWORD token;
    GPOBJ gothic;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    gothic = named(u"MS Gothic");
    GdipCreateSolidFill(BLACK, &black);
    typographic = new_format(TRUE, NO_CLIP | NO_WRAP);
    plain = new_format(FALSE, 0);
    refusals(gothic);
    sizes(gothic, named(u"MS PGothic"));
    places(gothic);
    lines(gothic);
    colors(gothic, family_of(DRAWFONT, sizeof DRAWFONT));
    units(gothic);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
