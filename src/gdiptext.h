/* GDI+ で文章の大きさを測るゲストが共に使う宣言と書き出し。gdiplus.h の後に取り込む。 */
#ifndef SAKE_GUEST_GDIPTEXT_H
#define SAKE_GUEST_GDIPTEXT_H

#include "gdi.h"
#include "gdipfam.h"

IMPORT DWORD WINAPI GdipCreateStringFormat(int flags, WORD language, GPOBJ *made);
IMPORT DWORD WINAPI GdipCloneStringFormat(GPOBJ format, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteStringFormat(GPOBJ format);
IMPORT DWORD WINAPI GdipStringFormatGetGenericTypographic(GPOBJ *made);
IMPORT DWORD WINAPI GdipSetStringFormatFlags(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatAlign(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatLineAlign(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatHotkeyPrefix(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatTrimming(GPOBJ format, DWORD value);
IMPORT DWORD WINAPI GdipSetStringFormatTabStops(GPOBJ format, REAL first, int count, const REAL *stops);
IMPORT DWORD WINAPI GdipSetStringFormatDigitSubstitution(GPOBJ format, WORD language, DWORD substitute);
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, REAL *bounds, int *fitted, int *lines);

/* 画素の単位。 */
#define PIXELS 2

/* `value` を 2 の `shift` 乗で割った数。 */
static inline REAL part(int value, int shift) {
    DWORD exponent = 127u + 31u - (DWORD)shift;
    DWORD rest = value < 0 ? (DWORD)-value : (DWORD)value;
    DWORD sign = value < 0 ? 0x80000000u : 0;
    if (value == 0) {
        return 0;
    }
    while ((rest & 0x80000000u) == 0) {
        rest <<= 1;
        exponent--;
    }
    return sign | (exponent << 23) | ((rest >> 8) & 0x7fffffu);
}

/* `size` バイトの書体 `font` だけの集まりの、初めの族。 */
static GPOBJ family_of(const void *font, int size) {
    GPOBJ collection = NULL;
    GPOBJ family = NULL;
    int found = 0;
    GdipNewPrivateFontCollection(&collection);
    GdipPrivateAddMemoryFont(collection, font, size);
    GdipGetFontCollectionFamilyList(collection, 1, &family, &found);
    return family;
}

/* 旗が `flags` の並べ方。`typographic` なら共有の活字の並べ方の写し。 */
static GPOBJ new_format(BOOL typographic, DWORD flags) {
    GPOBJ shared = NULL;
    GPOBJ made = NULL;
    if (typographic) {
        GdipStringFormatGetGenericTypographic(&shared);
        GdipCloneStringFormat(shared, &made);
        GdipSetStringFormatFlags(made, flags);
    } else {
        GdipCreateStringFormat((int)flags, 0, &made);
    }
    return made;
}

/* 測った答え: 状態、大きさの長方形、入った字の数、行の数。 */
static inline void say_measured(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format) {
    REAL bounds[4] = {UNSET, UNSET, UNSET, UNSET};
    int fitted = 0x55;
    int lines = 0x55;
    say_status(GdipMeasureString(graphics, text, length, font, rect, format, bounds, &fitted, &lines));
    say_words(bounds, 4);
    say(" ");
    say_dec((DWORD)fitted);
    say(" ");
    say_dec((DWORD)lines);
    end_line();
}

#endif
