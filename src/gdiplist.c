/* 機械の書体の族の全ての名前 (既定の言語・英語・日本語)。 */
#include "gdiplus.h"
#include "kzfont.h"
#include "gdipfam.h"
static GPOBJ list[2000];
IMPORT DWORD WINAPI GdipGetGenericFontFamilySansSerif(GPOBJ *);
IMPORT DWORD WINAPI GdipGetGenericFontFamilySerif(GPOBJ *);
IMPORT DWORD WINAPI GdipGetGenericFontFamilyMonospace(GPOBJ *);
void entry(void) {
    GPOBJ all = NULL; int found = 0; int i; DWORD token;
    static const U16 *const ASK[] = {u"MS Shell Dlg", u"MS Shell Dlg 2", u"Tahoma", u"System", u"MS Sans Serif", u"Meiryo", u"\u30e1\u30a4\u30ea\u30aa", u"MS Mincho", u"\uff2d\uff33 \u660e\u671d", u"Helv", u"Tms Rmn", u"Arial CE"};
    out = GetStdHandle(STD_OUTPUT_HANDLE); token = gp_start();
    for (i = 0; i < 12; i++) { GPOBJ f = (GPOBJ)UNSET; DWORD s = GdipCreateFontFamilyFromName(ASK[i], NULL, &f); say_dec((DWORD)i); say_made(" ask", s, &f); if (s == 0) say_name(" is", f, 0x409); }
    for (i = 0; i < 3; i++) { GPOBJ f = (GPOBJ)UNSET; DWORD s = (i == 0 ? GdipGetGenericFontFamilySansSerif : i == 1 ? GdipGetGenericFontFamilySerif : GdipGetGenericFontFamilyMonospace)(&f); say_made("generic", s, &f); if (s == 0) { say_name(" is", f, 0x409); say_cells(" cells", f, 0); } }
    GdipNewInstalledFontCollection(&all); GdipGetFontCollectionFamilyList(all, 2000, list, &found);
    say_value("found", 0, &found);
    for (i = 0; i < found; i++) { say_name("d", list[i], 0); say_name("e", list[i], 0x409); say_name("j", list[i], 0x411); }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
