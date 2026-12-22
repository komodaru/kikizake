#include "gp_font.h"
IMPORT void *WINAPI AddVectoredExceptionHandler(DWORD first, void *handler);
static void *jump[5]; static volatile int armed;
static LONG WINAPI caught(void *info) { DWORD *r = **(DWORD ***)info; (void)r; if (armed && (*(DWORD **)info)[0] == 0xc0000005u) { armed = 0; __builtin_longjmp(jump, 1); } return 0; }
#define TRY(e) ({ DWORD r_ = 0xdead; if (__builtin_setjmp(jump) == 0) { armed = 1; r_ = (e); armed = 0; } r_; })
static unsigned char work[4096];
static const U16 KIKI[] = u"Kikizake 7e471000";
static void u16put(DWORD at, DWORD v) { work[at] = (unsigned char)(v >> 8); work[at + 1] = (unsigned char)v; }
static DWORD table(const char *tag) {
    DWORD i;
    for (i = 0; i < work[5]; i++) {
        unsigned char *r = work + 12 + 16 * i;
        if (r[0] == (unsigned char)tag[0] && r[1] == (unsigned char)tag[1] && r[2] == (unsigned char)tag[2] && r[3] == (unsigned char)tag[3])
            return ((DWORD)r[10] << 8) | r[11];
    }
    return 0;
}
static void reset(void) { DWORD i; for (i = 0; i < sizeof FONT_OS2; i++) work[i] = FONT_OS2[i]; }
static void put_ptr(const char *n, DWORD s, GPOBJ p) { say(n); say("="); say_status(s); say(p == (GPOBJ)UNSET ? " unset" : p == NULL ? " null" : " made"); end_line(); }
static void val(const char *n, DWORD s, DWORD v) { say(n); say("="); say_status(s); say_words(&v, 1); end_line(); }
static void name_of(const char *n, GPOBJ f, DWORD lang) {
    U16 b[40]; DWORD i;
    for (i = 0; i < 40; i++) b[i] = 0xcccc;
    say(n); say("="); say_status(GdipGetFamilyName(f, b, lang));
    for (i = 0; i < 40; i++) { if (b[i] == 0) { say(" 0@"); say_dec(i); break; } if (b[i] == 0xcccc) break; say_hex(b[i]); say(","); }
    say(" tail "); say_hex(b[31]); say_hex(b[32]);
    end_line();
}
static void metrics(const char *n, GPOBJ f, int style) {
    U16 v[4] = {0xcccc, 0xcccc, 0xcccc, 0xcccc}; BOOL a = (BOOL)UNSET; DWORD i;
    say(n); say(" "); say_hex((DWORD)style); say("=");
    say_status(GdipGetEmHeight(f, style, v)); say(" "); say_status(GdipGetCellAscent(f, style, v + 1)); say(" ");
    say_status(GdipGetCellDescent(f, style, v + 2)); say(" "); say_status(GdipGetLineSpacing(f, style, v + 3)); say(" ");
    for (i = 0; i < 4; i++) { say_dec(v[i]); say(" "); }
    say_status(GdipIsStyleAvailable(f, style, &a)); say(" "); say_hex((DWORD)a);
    end_line();
}
static GPOBJ add(const char *n, GPOBJ *coll) {
    GPOBJ f = (GPOBJ)UNSET; DWORD s;
    s = GdipNewPrivateFontCollection(coll);
    refused("new", s);
    refused(n, GdipPrivateAddMemoryFont(*coll, work, sizeof FONT_OS2));
    s = GdipCreateFontFamilyFromName(KIKI, *coll, &f);
    put_ptr("family", s, f);
    return f;
}
static void font_state(const char *n, GPOBJ font) {
    int style = (int)UNSET, unit = (int)UNSET; REAL size = UNSET, h[4]; GPOBJ fam = (GPOBJ)UNSET;
    static const REAL dpi[4] = {0x42c00000, 0x42900000, 0x43160000, 0x3f800000}; DWORD i;
    say(n); say("="); say_status(GdipGetFontStyle(font, &style)); say(" "); say_hex((DWORD)style); say(" ");
    say_status(GdipGetFontSize(font, &size)); say(" "); say_hex(size); say(" ");
    say_status(GdipGetFontUnit(font, &unit)); say(" "); say_hex((DWORD)unit); say(" ");
    say_status(GdipGetFamily(font, &fam)); say(fam == (GPOBJ)UNSET ? " unset" : " fam");
    for (i = 0; i < 4; i++) { h[i] = UNSET; say(" "); say_status(GdipGetFontHeightGivenDPI(font, dpi[i], &h[i])); say_words(&h[i], 1); }
    end_line();
}
static void logfont(const char *n, GPOBJ font, GPOBJ g) {
    DWORD w[23], a[15], i;
    for (i = 0; i < 23; i++) w[i] = UNSET;
    for (i = 0; i < 15; i++) a[i] = UNSET;
    say(n); say(" w="); say_status(GdipGetLogFontW(font, g, w)); say_words(w, 23); end_line();
    say(n); say(" a="); say_status(GdipGetLogFontA(font, g, a)); say_words(a, 15); end_line();
}
void entry(void) {
    GPOBJ coll = NULL, coll2 = NULL, f, g, p, list[8]; int n, i, j; DWORD s, t; U16 out16;
    static const U16 *names[] = {u"kikizake 7E471000", u"Kikizake 7e471000 ", u" Kikizake 7e471000", u"@Kikizake 7e471000", u"", u"Kikizake", u"Kikizake 7e471000 Regular", u"Kikizake 7e471000 and a very long name that has over 32 units"};
    static const REAL sizes[] = {0x41400000, 0, 0x80000000, 0xbf800000, 0x7fc00000, 0x7f800000, 0x00000001, 0x3dcccccd, 0x41345678, 0x47c35000, 0x4b000000};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    AddVectoredExceptionHandler(1, (void *)caught);
    f = (GPOBJ)UNSET; { s = TRY(GdipCreateFontFamilyFromName(KIKI, NULL, &f)); put_ptr("early.name", s, f); }
    f = (GPOBJ)UNSET; { s = TRY(GdipNewPrivateFontCollection(&f)); put_ptr("early.private", s, f); }
    f = (GPOBJ)UNSET; { s = TRY(GdipNewInstalledFontCollection(&f)); put_ptr("early.installed", s, f); }
    f = (GPOBJ)UNSET; { s = TRY(GdipGetGenericFontFamilySansSerif(&f)); put_ptr("early.sans", s, f); }
    t = gp_start();
    f = (GPOBJ)UNSET;
    refused("null.name", TRY(GdipCreateFontFamilyFromName(NULL, NULL, &f)));
    refused("null.nameout", TRY(GdipCreateFontFamilyFromName(KIKI, NULL, NULL)));
    f = (GPOBJ)UNSET; { s = TRY(GdipCreateFontFamilyFromName(KIKI, NULL, &f)); put_ptr("absent", s, f); }
    refused("null.clone", TRY(GdipCloneFontFamily(NULL, &f))); refused("null.delete", TRY(GdipDeleteFontFamily(NULL)));
    refused("null.famname", TRY(GdipGetFamilyName(NULL, NULL, 0))); 
    refused("null.em", TRY(GdipGetEmHeight(NULL, 0, &out16))); refused("null.ascent", TRY(GdipGetCellAscent(NULL, 0, &out16)));
    refused("null.descent", TRY(GdipGetCellDescent(NULL, 0, &out16))); refused("null.line", TRY(GdipGetLineSpacing(NULL, 0, &out16)));
    refused("null.style", TRY(GdipIsStyleAvailable(NULL, 0, &n)));
    refused("null.sans", TRY(GdipGetGenericFontFamilySansSerif(NULL))); refused("null.serif", TRY(GdipGetGenericFontFamilySerif(NULL))); refused("null.mono", TRY(GdipGetGenericFontFamilyMonospace(NULL)));
    refused("null.installed", TRY(GdipNewInstalledFontCollection(NULL))); refused("null.private", TRY(GdipNewPrivateFontCollection(NULL)));
    refused("null.delpriv", TRY(GdipDeletePrivateFontCollection(NULL))); p = NULL; refused("null.delpriv2", TRY(GdipDeletePrivateFontCollection(&p)));
    refused("null.addmem", TRY(GdipPrivateAddMemoryFont(NULL, FONT_OS2, sizeof FONT_OS2))); refused("null.addfile", TRY(GdipPrivateAddFontFile(NULL, KIKI)));
    refused("null.count", TRY(GdipGetFontCollectionFamilyCount(NULL, &n))); refused("null.list", TRY(GdipGetFontCollectionFamilyList(NULL, 1, list, &n)));
    refused("null.font", TRY(GdipCreateFont(NULL, sizes[0], 0, 3, &p)));
    refused("null.clonefont", TRY(GdipCloneFont(NULL, &p))); refused("null.delfont", TRY(GdipDeleteFont(NULL)));
    refused("null.getfam", TRY(GdipGetFamily(NULL, &p))); refused("null.getstyle", TRY(GdipGetFontStyle(NULL, &n))); refused("null.getsize", TRY(GdipGetFontSize(NULL, &s)));
    refused("null.getunit", TRY(GdipGetFontUnit(NULL, &n))); refused("null.height", TRY(GdipGetFontHeight(NULL, NULL, &s))); refused("null.heightdpi", TRY(GdipGetFontHeightGivenDPI(NULL, sizes[0], &s)));
    refused("null.logw", TRY(GdipGetLogFontW(NULL, NULL, list))); refused("null.loga", TRY(GdipGetLogFontA(NULL, NULL, list)));
    gp_flush();
    f = (GPOBJ)UNSET; s = GdipGetGenericFontFamilySansSerif(&f); put_ptr("sans", s, f); name_of("sans.name", f, 0);
    g = (GPOBJ)UNSET; s = GdipGetGenericFontFamilySerif(&g); put_ptr("serif", s, g); name_of("serif.name", g, 0);
    p = (GPOBJ)UNSET; s = GdipGetGenericFontFamilyMonospace(&p); put_ptr("mono", s, p); name_of("mono.name", p, 0);
    metrics("sans.m", f, 0); metrics("serif.m", g, 0); metrics("mono.m", p, 0);
    { GPOBJ f2 = NULL; GdipGetGenericFontFamilySansSerif(&f2); refused("sans.same", f == f2); GdipDeleteFontFamily(f2); GdipDeleteFontFamily(f); f2 = NULL; GdipGetGenericFontFamilySansSerif(&f2); refused("sans.same.after", f == f2); }
    { GPOBJ a = NULL, b = NULL; refused("inst", TRY(GdipNewInstalledFontCollection(&a))); refused("inst", TRY(GdipNewInstalledFontCollection(&b))); refused("inst.same", a == b);
      n = -7; refused("inst.count", TRY(GdipGetFontCollectionFamilyCount(a, &n))); val("inst.count>0", 0, n > 0); refused("inst.add", TRY(GdipPrivateAddMemoryFont(a, FONT_OS2, sizeof FONT_OS2))); 
      j = n; n = -7; refused("inst.count2", TRY(GdipGetFontCollectionFamilyCount(a, &n))); val("inst.more", 0, (DWORD)(n - j)); }
    gp_flush();
    /* 集まり */
    reset();
    refused("priv", TRY(GdipNewPrivateFontCollection(&coll))); 
    n = -7; { s = TRY(GdipGetFontCollectionFamilyCount(coll, &n)); val("count0", s, (DWORD)n); } { s = TRY(GdipGetFontCollectionFamilyCount(coll, NULL)); val("count.null", s, 0); }
    refused("add.null", TRY(GdipPrivateAddMemoryFont(coll, NULL, 5))); refused("add.zero", TRY(GdipPrivateAddMemoryFont(coll, work, 0))); refused("add.neg", TRY(GdipPrivateAddMemoryFont(coll, work, -1))); refused("add.short", TRY(GdipPrivateAddMemoryFont(coll, work, 100)));
    refused("add.trash", TRY(GdipPrivateAddMemoryFont(coll, names, 200))); refused("addfile.null", TRY(GdipPrivateAddFontFile(coll, NULL))); refused("addfile.absent", TRY(GdipPrivateAddFontFile(coll, u"C:\\absent\\font.ttf"))); refused("addfile.empty", TRY(GdipPrivateAddFontFile(coll, u""))); refused("addfile.notfont", TRY(GdipPrivateAddFontFile(coll, u"C:\\Windows\\win.ini")));
    gp_flush();
    refused("add", TRY(GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2))); n = -7; { s = TRY(GdipGetFontCollectionFamilyCount(coll, &n)); val("count1", s, (DWORD)n); }
    refused("add", TRY(GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2))); n = -7; { s = TRY(GdipGetFontCollectionFamilyCount(coll, &n)); val("count2", s, (DWORD)n); }
    f = (GPOBJ)UNSET; s = GdipCreateFontFamilyFromName(KIKI, coll, &f); put_ptr("found", s, f);
    g = (GPOBJ)UNSET; s = GdipCreateFontFamilyFromName(KIKI, coll, &g); put_ptr("again", s, g); refused("same", f == g);
    g = (GPOBJ)UNSET; s = GdipCloneFontFamily(f, &g); put_ptr("clone", s, g); refused("clone.same", f == g); refused("clone.null", TRY(GdipCloneFontFamily(f, NULL)));
    g = (GPOBJ)UNSET; { s = TRY(GdipCreateFontFamilyFromName(KIKI, NULL, &g)); put_ptr("installed?", s, g); }
    for (i = 0; i < 8; i++) { g = (GPOBJ)UNSET; s = GdipCreateFontFamilyFromName(names[i], coll, &g); put_ptr("by", s, g); }
    for (i = -1; i < 4; i++) { list[0] = list[1] = (GPOBJ)UNSET; n = -7; s = GdipGetFontCollectionFamilyList(coll, i, list, &n); val("list", s, (DWORD)n); put_ptr(" 0", 0, list[0]); put_ptr(" 1", 0, list[1]); if (i > 0) refused(" same", list[0] == f); }
    refused("list.nofound", TRY(GdipGetFontCollectionFamilyList(coll, 1, list, NULL))); refused("list.nolist", TRY(GdipGetFontCollectionFamilyList(coll, 1, NULL, &n))); refused("list.nolist0", TRY(GdipGetFontCollectionFamilyList(coll, 0, NULL, &n)));
    gp_flush();
    { static const DWORD langs[] = {0, 0x409, 0x411, 0x9, 0x400, 0x7f, 0x1ffff}; for (i = 0; i < 7; i++) name_of("name", f, langs[i]); refused("name.null", TRY(GdipGetFamilyName(f, NULL, 0))); }
    for (i = -1; i < 18; i++) metrics("m", f, i);
    metrics("m", f, 0x7fffffff); metrics("m", f, (int)0x80000000);
    refused("em.null", TRY(GdipGetEmHeight(f, 0, NULL))); refused("ascent.null", TRY(GdipGetCellAscent(f, 0, NULL))); refused("line.null", TRY(GdipGetLineSpacing(f, 0, NULL))); refused("avail.null", TRY(GdipIsStyleAvailable(f, 0, NULL)));
    gp_flush();
    for (i = 0; i < 11; i++) { p = (GPOBJ)UNSET; s = GdipCreateFont(f, sizes[i], 0, 2, &p); say_hex(sizes[i]); put_ptr(" size", s, p); if (s == 0) { font_state("  st", p); logfont("  lf", p, NULL); } }
    for (i = -1; i < 9; i++) { p = (GPOBJ)UNSET; s = GdipCreateFont(f, 0x41345678, 0, i, &p); say_dec((DWORD)i); put_ptr(" unit", s, p); if (s == 0) font_state("  st", p); }
    for (i = -1; i < 18; i++) { p = (GPOBJ)UNSET; s = GdipCreateFont(f, 0x41345678, i, 2, &p); say_dec((DWORD)i); put_ptr(" style", s, p); if (s == 0) { font_state("  st", p); logfont("  lf", p, NULL); } }
    refused("font.nullout", TRY(GdipCreateFont(f, sizes[0], 0, 3, NULL)));
    gp_flush();
    /* 描く先を通す */
    { static const DWORD pf[1] = {0x26200a}; GPOBJ bmp = NULL, gr = NULL, bmp2 = NULL, gr2 = NULL; int k;
      static const REAL ps[3] = {ONE, 0x40000000, 0x3f400000};
      GdipCreateBitmapFromScan0(16, 16, 0, pf[0], NULL, &bmp); GdipBitmapSetResolution(bmp, 0x42c00000, 0x42c00000); GdipGetImageGraphicsContext(bmp, &gr);
      GdipCreateBitmapFromScan0(16, 16, 0, pf[0], NULL, &bmp2); GdipBitmapSetResolution(bmp2, 0x43160000, 0x42900000); GdipGetImageGraphicsContext(bmp2, &gr2);
      for (i = 0; i < 7; i++) { if (i == 1) continue; p = NULL; GdipCreateFont(f, 0x41345678, 0, i, &p); if (p == NULL) continue;
        for (j = 0; j < 7; j++) for (k = 0; k < 3; k++) { REAL h = UNSET, h2 = UNSET; if (j == 1) continue; GdipSetPageUnit(gr, j); GdipSetPageScale(gr, ps[k]); GdipSetPageUnit(gr2, j); GdipSetPageScale(gr2, ps[k]);
          say("h "); say_dec((DWORD)i); say(" "); say_dec((DWORD)j); say(" "); say_dec((DWORD)k); say("="); say_status(GdipGetFontHeight(p, gr, &h)); say_words(&h, 1); say(" "); say_status(GdipGetFontHeight(p, gr2, &h2)); say_words(&h2, 1); end_line();
          logfont(" l1", p, gr); logfont(" l2", p, gr2); gp_flush(); }
        { REAL h = UNSET; { s = TRY(GdipGetFontHeight(p, NULL, &h)); val("h.null", s, h); } { s = TRY(GdipGetFontHeight(p, gr, NULL)); val("h.nullout", s, 0); } { s = TRY(GdipGetFontHeightGivenDPI(p, sizes[0], NULL)); val("hd.nullout", s, 0); } } }
      GdipSetPageUnit(gr, 2); GdipSetPageScale(gr, ONE); GdipCreateFont(f, 0x41a00000, 0, 2, &p);
      { static const REAL deg[] = {0x41f00000, 0x42b40000, 0x43340000, 0xc1f00000, 0x3dcccccd}; for (i = 0; i < 5; i++) { GdipRotateWorldTransform(gr, deg[i], 0); logfont("rot", p, gr); { s = TRY(GdipGetFontHeight(p, gr, &s)); val("rot.h", s, s); } } GdipScaleWorldTransform(gr, 0x40000000, 0x3f000000, 0); logfont("scale", p, gr); GdipScaleWorldTransform(gr, ONE, 0xbf800000, 0); logfont("flip", p, gr); }
      refused("log.null", TRY(GdipGetLogFontW(p, gr, NULL))); refused("log.nulla", TRY(GdipGetLogFontA(p, gr, NULL))); }
    gp_flush();
    /* 書体の数を変える */
    { DWORD os2, hhea; int asc, dsc; static const int W[6][2] = {{200, 60}, {300, 100}, {100, 20}, {0, 0}, {40000, 100}, {200, 65535}}; static const int H[7][3] = {{200, -60, 0}, {250, -100, 30}, {150, -20, 50}, {200, 60, 10}, {-20, -60, 5}, {200, -60, -50}, {0, 0, 0}};
      reset(); os2 = table("OS/2"); hhea = table("hhea"); (void)asc; (void)dsc;
      for (i = 0; i < 6; i++) for (j = 0; j < 7; j++) for (n = 0; n < 2; n++) { reset(); u16put(os2 + 74, (DWORD)W[i][0]); u16put(os2 + 76, (DWORD)W[i][1]); u16put(hhea + 4, (DWORD)H[j][0]); u16put(hhea + 6, (DWORD)H[j][1]); u16put(hhea + 8, (DWORD)H[j][2]);
        u16put(os2 + 68, 210); u16put(os2 + 70, (DWORD)-70); u16put(os2 + 72, 33); u16put(os2 + 62, n ? 0xc0 : 0x40);
        say("vary "); say_dec((DWORD)i); say_dec((DWORD)j); say_dec((DWORD)n); end_line(); coll2 = NULL; f = add("add", &coll2); if (f != (GPOBJ)UNSET && f != NULL) metrics("vm", f, 0); GdipDeletePrivateFontCollection(&coll2); gp_flush(); }
      /* 太さと斜体 */
      for (i = 0; i < 6; i++) { static const DWORD sel[6] = {0x40, 0x20, 0x01, 0x21, 0x200, 0}; static const DWORD wt[6] = {400, 700, 400, 700, 400, 900}; static const DWORD mac[6] = {0, 1, 2, 3, 0, 0}; reset(); u16put(os2 + 62, sel[i]); u16put(os2 + 4, wt[i]); u16put(table("head") + 44, mac[i]);
        say("sel "); say_dec((DWORD)i); end_line(); coll2 = NULL; f = add("add", &coll2); if (f != (GPOBJ)UNSET && f != NULL) { for (j = 0; j < 5; j++) metrics("sm", f, j); for (j = 0; j < 5; j++) { p = (GPOBJ)UNSET; s = GdipCreateFont(f, 0x41345678, j, 2, &p); put_ptr("sf", s, p); if (s == 0) logfont("sl", p, NULL); } }
        gp_flush(); }
    }
    refused("delpriv", TRY(GdipDeletePrivateFontCollection(&coll))); put_ptr("delpriv", 0, coll);
    GdiplusShutdown(t);
    gp_flush();
    ExitProcess(42);
}
