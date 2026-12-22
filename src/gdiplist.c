/*
 * 機械の書体の族の名前と寸法の列挙 (GdipNewInstalledFontCollection)、別名の指す族、共通の族。
 *
 * sake は、この出力 (1252 は CI の Windows の gdiplist.golden、932 は日本語版 Windows の gdiplist.932.txt) から機械の族の表を作る
 * (crates/sake/build/families.rs)。族の寸法の読み出しは、機械の書体の控えの有無で最後のエラーを変えるので、状態だけを書く。
 */
#include "gdiplus.h"
#include "kzfont.h"
#include "gdipfam.h"

IMPORT DWORD WINAPI GdipGetGenericFontFamilySansSerif(GPOBJ *made);
IMPORT DWORD WINAPI GdipGetGenericFontFamilySerif(GPOBJ *made);
IMPORT DWORD WINAPI GdipGetGenericFontFamilyMonospace(GPOBJ *made);

#define MOST 2000

static GPOBJ families[MOST];
static GPOBJ painter;

/* 名前を、0 の前まで四桁の 16 進で続けて書く。 */
static void say_units(const U16 *text) {
    static const char DIGITS[] = "0123456789abcdef";
    char four[5];
    say(" ");
    for (; *text != 0; text++) {
        four[0] = DIGITS[*text >> 12];
        four[1] = DIGITS[*text >> 8 & 15];
        four[2] = DIGITS[*text >> 4 & 15];
        four[3] = DIGITS[*text & 15];
        four[4] = 0;
        say(four);
    }
}

static void say_called(GPOBJ family, DWORD language) {
    U16 text[33];
    GdipGetFamilyName(family, text, language);
    say_units(text);
}

/* 英語・日本語・既定の言語・LOGFONT の名前と、四つの寸法と、LOGFONT の文字集合。 */
static void say_family(const char *name, GPOBJ family) {
    U16 cells[4] = {0, 0, 0, 0};
    DWORD log[23];
    GPOBJ font = NULL;
    DWORD i;
    GdipCreateFont(family, ONE, 0, 2, &font);
    GdipGetLogFontW(font, painter, log);
    GdipDeleteFont(font);
    GdipGetEmHeight(family, 0, cells);
    GdipGetCellAscent(family, 0, cells + 1);
    GdipGetCellDescent(family, 0, cells + 2);
    GdipGetLineSpacing(family, 0, cells + 3);
    say(name);
    say_called(family, 0x409);
    say_called(family, 0x411);
    say_called(family, 0);
    say_units((const U16 *)(log + 7));
    for (i = 0; i < 4; i++) {
        say(" ");
        say_dec(cells[i]);
    }
    say(" ");
    say_dec(log[5] >> 24);
    end_line();
}

static void aliases(void) {
    static const U16 *const NAMES[] = {
        u"Arial Baltic", u"Arial CE", u"Arial CYR", u"Arial Greek", u"Arial TUR", u"Courier", u"Courier New Baltic", u"Courier New CE",
        u"Courier New CYR", u"Courier New Greek", u"Courier New TUR", u"Fixedsys", u"Helv", u"Helvetica", u"MS Sans Serif", u"MS Serif",
        u"MS Shell Dlg", u"MS Shell Dlg 2", u"Small Fonts", u"System", u"Tahoma Armenian", u"Terminal", u"Times", u"Times New Roman Baltic",
        u"Times New Roman CE", u"Times New Roman CYR", u"Times New Roman Greek", u"Times New Roman TUR", u"Tms Rmn", u"No such face",
        u"\uff2d\uff33 \u30b7\u30b9\u30c6\u30e0",
    };
    DWORD i;
    for (i = 0; i < sizeof NAMES / sizeof NAMES[0]; i++) {
        GPOBJ family = NULL;
        DWORD status = GdipCreateFontFamilyFromName(NAMES[i], NULL, &family);
        say("alias");
        say_units(NAMES[i]);
        say(" ");
        say_dec(status);
        if (family != NULL) {
            say_called(family, 0x409);
        }
        end_line();
    }
}

void entry(void) {
    GPOBJ installed = NULL;
    GPOBJ image;
    GPOBJ family = NULL;
    int count = 0;
    int found = 0;
    int i;
    DWORD token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    painter = new_canvas(&image);
    GdipGetGenericFontFamilySansSerif(&family);
    say_family("sans", family);
    GdipGetGenericFontFamilySerif(&family);
    say_family("serif", family);
    GdipGetGenericFontFamilyMonospace(&family);
    say_family("mono", family);
    aliases();
    GdipNewInstalledFontCollection(&installed);
    SetLastError(MARK);
    GdipGetFontCollectionFamilyCount(installed, &count);
    GdipGetFontCollectionFamilyList(installed, MOST, families, &found);
    say_value("count", 0, &count);
    say_value("found", 0, &found);
    for (i = 0; i < found; i++) {
        say_family("family", families[i]);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
