#include "gdiplus.h"
#include "gdipfam.h"
#include "kzfont.h"
typedef struct { int first, count; } RANGE;
IMPORT DWORD WINAPI GdipCreateStringFormat(int flags, U16 language, GPOBJ *made);
IMPORT DWORD WINAPI GdipCloneStringFormat(GPOBJ f, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteStringFormat(GPOBJ f);
IMPORT DWORD WINAPI GdipStringFormatGetGenericDefault(GPOBJ *made);
IMPORT DWORD WINAPI GdipStringFormatGetGenericTypographic(GPOBJ *made);
IMPORT DWORD WINAPI GdipSetStringFormatFlags(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatAlign(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatLineAlign(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatHotkeyPrefix(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatTrimming(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatMeasurableCharacterRanges(GPOBJ format, int count, const RANGE *ranges);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ graphics, int value);
IMPORT DWORD WINAPI GdipGetRegionBounds(GPOBJ region, GPOBJ graphics, REAL *rect);
IMPORT DWORD WINAPI GdipCreateRegion(GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteRegion(GPOBJ r);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ g, const U16 *s, int n, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ g, const U16 *s, int n, GPOBJ font, const REAL *rect, GPOBJ format, REAL *bounds, int *chars, int *lines);
IMPORT DWORD WINAPI GdipMeasureCharacterRanges(GPOBJ g, const U16 *s, int n, GPOBJ font, const REAL *rect, GPOBJ format, int count, GPOBJ *regions);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD c, GPOBJ *b);
IMPORT DWORD WINAPI GdipGraphicsClear(GPOBJ g, DWORD c);
static GPOBJ kz_family(void) {
    static GPOBJ coll; GPOBJ fam = NULL; int n = 0;
    if (!coll) { GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, FONT_OS2, sizeof FONT_OS2); }
    GdipGetFontCollectionFamilyList(coll, 1, &fam, &n); return fam;
}
static GPOBJ named(const char *s) { U16 w[40]; int i = 0; GPOBJ f = NULL; for (; s[i]; i++) w[i] = (U16)(unsigned char)s[i]; w[i] = 0; GdipCreateFontFamilyFromName(w, NULL, &f); return f; }
static REAL reg[32][4];
/* 測る: bounds, n, lines, 字ごとの範囲 */
static void measure(GPOBJ g, const U16 *s, int n, GPOBJ font, const REAL *rect, GPOBJ fmt, int each) {
    REAL b[4] = {UNSET, UNSET, UNSET, UNSET}; int c = 0x55, l = 0x55, i;
    say_status(GdipMeasureString(g, s, n, font, rect, fmt, b, &c, &l)); say_words(b, 4); say(" "); say_dec((DWORD)c); say(" "); say_dec((DWORD)l);
    if (each && n > 0 && n < 32) {
        RANGE r[32]; GPOBJ rg[32]; 
        for (i = 0; i < n; i++) { r[i].first = i; r[i].count = 1; GdipCreateRegion(&rg[i]); }
        GdipSetStringFormatMeasurableCharacterRanges(fmt, n, r);
        say(" |"); say_status(GdipMeasureCharacterRanges(g, s, n, font, rect, fmt, n, rg));
        for (i = 0; i < n; i++) { REAL q[4] = {UNSET, UNSET, UNSET, UNSET}; GdipGetRegionBounds(rg[i], g, q); say(" ;"); say_words(q, 4); GdipDeleteRegion(rg[i]); }
    }
    end_line();
}
