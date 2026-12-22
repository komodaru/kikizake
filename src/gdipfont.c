#include "gp_font.h"
#include "faces.h"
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

IMPORT DWORD WINAPI GdipCreateMatrix2(REAL, REAL, REAL, REAL, REAL, REAL, GPOBJ *);
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ, GPOBJ);
IMPORT DWORD WINAPI GdipCreateMatrix(GPOBJ *);
IMPORT DWORD WINAPI GdipRotateMatrix(GPOBJ, REAL, int);
IMPORT DWORD WINAPI GdipGetMatrixElements(GPOBJ, REAL *);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ);
IMPORT HANDLE WINAPI AddFontMemResourceEx(const void *, DWORD, void *, DWORD *);
static void short_log(const char *n, GPOBJ font, GPOBJ g) {
    DWORD w[23], i; for (i = 0; i < 23; i++) w[i] = UNSET;
    say(n); say("="); say_status(TRY(GdipGetLogFontW(font, g, w))); say_words(w, 8); end_line();
}
static void rename_face(DWORD c) { /* 名前の表の「Kikizake 7」の 7 を替える */
    DWORD i; for (i = 0; i + 1 < sizeof FONT_OS2; i++) { if (work[i] == '7' && work[i + 1] == 'e') work[i] = (unsigned char)c; if (work[i] == 0 && work[i + 1] == '7' && work[i + 2] == 0 && work[i + 3] == 'e') work[i + 1] = (unsigned char)c; }
}
static void variant(int bold, int italic, DWORD asc) { DWORD os2; reset(); os2 = table("OS/2"); u16put(os2 + 62, (bold ? 0x20u : 0) | (italic ? 1u : 0) | (bold || italic ? 0 : 0x40u)); u16put(os2 + 4, bold ? 700 : 400); u16put(table("head") + 44, (bold ? 1u : 0) | (italic ? 2u : 0)); u16put(os2 + 74, asc); u16put(os2 + 76, 10); u16put(table("hhea") + 4, 1); u16put(table("hhea") + 6, 0); u16put(table("hhea") + 8, 0); }
static void from_log(const char *n, HDC dc, const DWORD *w, int wide) {
    GPOBJ font = (GPOBJ)UNSET, fam = NULL; DWORD s = TRY(wide ? GdipCreateFontFromLogfontW(dc, w, &font) : GdipCreateFontFromLogfontA(dc, w, &font));
    put_ptr(n, s, font);
    if (s == 0) { int st = 0, u = 0; REAL z = 0; GdipGetFontStyle(font, &st); GdipGetFontUnit(font, &u); GdipGetFontSize(font, &z); say("  "); say_hex((DWORD)st); say_hex((DWORD)u); say(" "); say_hex(z); end_line(); GdipGetFamily(font, &fam); name_of("  n", fam, 0); }
}
void entry(void) {
    GPOBJ coll, f, g, p, bmp, gr, bmp2, gr2, m; int n, i, j, k; DWORD s, t; GPOBJ list[8];
    out = GetStdHandle(STD_OUTPUT_HANDLE); AddVectoredExceptionHandler(1, (void *)caught);
    t = gp_start(); reset();

    for (i = 1; i < 16; i++) for (k = 0; k < 2; k++) { static const unsigned char *FF[4] = {FACE0, FACE1, FACE2, FACE3}; static const DWORD LL[4] = {sizeof FACE0, sizeof FACE1, sizeof FACE2, sizeof FACE3}; static U16 nm[] = u"Sake Set XX"; char c1 = (char)('A' + i), c2 = (char)('a' + k); nm[9] = (U16)c1; nm[10] = (U16)c2;
        GdipNewPrivateFontCollection(&coll); say("set "); say_dec((DWORD)i); say(" "); say_dec((DWORD)k); end_line();
        for (j = 0; j < 4; j++) { int q = k ? 3 - j : j; if (i >> q & 1) { DWORD z; for (z = 0; z < LL[q]; z++) work[z] = FF[q][z]; for (z = 0; z + 3 < LL[q]; z++) { if (work[z] == 'X' && work[z + 1] == 'X') { work[z] = (unsigned char)c1; work[z + 1] = (unsigned char)c2; } if (work[z] == 0 && work[z + 1] == 'X' && work[z + 2] == 0 && work[z + 3] == 'X') { work[z + 1] = (unsigned char)c1; work[z + 3] = (unsigned char)c2; } } GdipPrivateAddMemoryFont(coll, work, (int)LL[q]); } }
        n = -1; GdipGetFontCollectionFamilyCount(coll, &n); f = NULL; GdipCreateFontFamilyFromName(nm, coll, &f); refused("n", (DWORD)n); if (f) for (j = 0; j < 9; j++) { metrics(" m", f, j); p = (GPOBJ)UNSET; s = GdipCreateFont(f, ONE, j, 2, &p); refused(" f", s); } }
    { static const U16 *nn[] = {u"Sake Latin", u"\u9152 \u66f8\u4f53", u"Sake Thin", u"Sake Heavy"}; GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, JPFACE, sizeof JPFACE); GdipPrivateAddMemoryFont(coll, THIN, sizeof THIN); GdipPrivateAddMemoryFont(coll, HEAVY, sizeof HEAVY); for (i = 0; i < 4; i++) { f = NULL; s = GdipCreateFontFamilyFromName(nn[i], coll, &f); put_ptr("jp", s, f); if (f) { name_of(" 0", f, 0); name_of(" 411", f, 0x411); name_of(" 409", f, 0x409); name_of(" 811", f, 0x811); for (j = 0; j < 4; j++) metrics(" m", f, j); } }
      for (i = 0; i < 4; i++) { f = NULL; s = GdipCreateFontFamilyFromName(nn[i], coll, &f); GdipCreateFont(f, 0x41a00000, 0, 2, &p); { GPOBJ b = new_bitmap(8, 8, 0x26200a), q; GdipGetImageGraphicsContext(b, &q); short_log(" log", p, q); GdipCreateFont(f, 0x41a00000, 3, 2, &p); short_log(" log", p, q); } } }
    /* 消した集まり */
    reset(); GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f); list[0] = NULL; GdipGetFontCollectionFamilyList(coll, 1, list, &n); refused("list.same", list[0] == f);
    p = NULL; GdipCreateFont(f, 0x41345678, 0, 3, &p); refused("del", GdipDeletePrivateFontCollection(&coll)); name_of("after", f, 0); metrics("after", f, 0); g = NULL; s = TRY(GdipCloneFontFamily(f, &g)); put_ptr("after.clone", s, g); font_state("after.font", p); g = NULL; s = TRY(GdipGetFamily(p, &g)); put_ptr("after.fam", s, g); g = NULL; s = TRY(GdipCloneFont(p, &g)); put_ptr("after.clonefont", s, g); font_state("after.clone", g); 
    reset(); GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f); p = NULL; GdipCreateFont(f, 0x41345678, 0, 3, &p); g = NULL; GdipCloneFont(p, &g); refused("same?", g == p); refused("delfam", TRY(GdipDeleteFontFamily(f))); font_state("delfam.font", p); metrics("delfam", f, 0); refused("delfam", TRY(GdipDeleteFontFamily(f))); metrics("delfam", f, 0); refused("delfont", TRY(GdipDeleteFont(p))); font_state("delfont.clone", g); s = TRY(GdipCreateFontFamilyFromName(KIKI, coll, &p)); put_ptr("re", s, p); refused("re.same", p == f);
    /* 寸法の残り */
    { static const int V[12][8] = {{0, 50, 200, -60, 7, 0x40, 256, 0}, {50, 0, 200, -60, 7, 0x40, 256, 0}, {100, 40000, 200, -60, 7, 0x40, 256, 0}, {0, 0, 200, -32768, 7, 0x40, 256, 0}, {100, 50, 200, 60, 7, 0x80, 256, 60}, {100, 50, 200, 60, 7, 0x80, 256, -70}, {60, 40, 80, -30, -5, 0x40, 2048, 0}, {60, 40, 80, -30, 5, 0x40, 16, 0}, {60, 40, 80, -30, 5, 0x40, 15, 0}, {60, 40, 80, -30, 5, 0x40, 0, 0}, {60, 40, 80, -30, 5, 0x40, 16384, 0}, {60, 40, 80, -30, 5, 0x40, 65535, 0}};
      for (i = 0; i < 12; i++) { DWORD o, h; const int *v = V[i]; reset(); o = table("OS/2"); h = table("hhea"); u16put(o + 74, (DWORD)v[0]); u16put(o + 76, (DWORD)v[1]); u16put(h + 4, (DWORD)v[2]); u16put(h + 6, (DWORD)v[3]); u16put(h + 8, (DWORD)v[4]); u16put(o + 62, (DWORD)v[5]); u16put(table("head") + 18, (DWORD)v[6]); u16put(o + 68, (DWORD)(v[7] - 5)); u16put(o + 70, (DWORD)v[7]); u16put(o + 72, (DWORD)(v[7] / 2)); GdipNewPrivateFontCollection(&coll); say("dim "); say_dec((DWORD)i); refused(" add", GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2)); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f); if (f) metrics(" m", f, 0); } }
    /* 高さの丸め */
    reset(); GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f);
    bmp = new_bitmap(16, 16, 0x26200a); GdipBitmapSetResolution(bmp, 0x42c00000, 0x42c00000); GdipGetImageGraphicsContext(bmp, &gr); bmp2 = new_bitmap(16, 16, 0x26200a); GdipBitmapSetResolution(bmp2, 0x43160000, 0x42900000); GdipGetImageGraphicsContext(bmp2, &gr2);
    { static const REAL z[] = {0x00000001, 0x3e800000, 0x3effffff, 0x3f000000, 0x3f000001, 0x3fc00000, 0x3fbfffff, 0x40200000, 0x40600000, 0x4b000000, 0x4b000001, 0x4effffff, 0x4f000000, 0x4f000001, 0x5f000000, 0x7f7fffff, 0x7f800000, 0x7fc00000};
      static const REAL d[] = {0, 0x80000000, 0xc2c00000, 0x7fc00000, 0x7f800000, 0x7f7fffff, 0x42c10000};
      for (i = 0; i < 18; i++) for (j = 2; j < 4; j++) { p = NULL; s = GdipCreateFont(f, z[i], i % 16, j, &p); say_hex(z[i]); say_dec((DWORD)j); refused(" z", s); if (s == 0) { REAL h = UNSET; short_log(" l", p, gr); s = GdipGetFontHeight(p, gr, &h); val(" h", s, h); } }
      p = NULL; GdipCreateFont(f, 0x41345678, 0, 3, &p); for (i = 0; i < 7; i++) { REAL h = UNSET; s = TRY(GdipGetFontHeightGivenDPI(p, d[i], &h)); val("dpi", s, h); }
      for (i = -1; i < 33; i++) { GPOBJ q = NULL; GdipCreateFont(f, 0x41345678, i, 2, &q); short_log("sty", q, gr); } }
    gp_flush();
    /* 向き */
    p = NULL; GdipCreateFont(f, 0x41a00000, 0, 2, &p); g = NULL; GdipCreateFont(f, 0x41345678, 0, 3, &g);
    { static const REAL deg[] = {0x3dcccccd,0x3e4ccccd,0x3f000000,0x3f800000,0x40a00000,0x41200000,0x41700000,0x41a00000,0x41c80000,0x41f00000,0x420c0000,0x42200000,0x42340000,0x42480000,0x42700000,0x428c0000,0x42960000,0x42a00000,0x42b40000,0x42b43333,0x42b3cccd,0x42c80000,0x42f00000,0x43070000,0x43160000,0x43340000,0x43520000,0x43610000,0x43700000,0x43870000,0x4387199a,0x4386e666,0x43960000,0x439d8000,0x43a50000,0x43b38000,0x43b3f333,0xbdcccccd,0xc1f00000,0xc2b40000};
      for (i = 0; i < 40; i++) { REAL e[6]; DWORD w1[23], w2[23]; m = NULL; GdipCreateMatrix(&m); GdipRotateMatrix(m, deg[i], 0); GdipGetMatrixElements(m, e); GdipSetWorldTransform(gr, m); GdipSetWorldTransform(gr2, m); say("deg "); say_hex(deg[i]); say_words(e, 4); s = GdipGetLogFontW(p, gr, w1); say(" | "); say_dec(s); say_words(w1, 4); s = GdipGetLogFontW(g, gr2, w2); say(" | "); say_dec(s); say_words(w2, 4); end_line(); GdipDeleteMatrix(m); } }
    for (i = 0; i < 300; i++) { REAL e[4]; DWORD w1[23], w2[23]; REAL h1 = UNSET, h2 = UNSET; for (j = 0; j < 4; j++) { e[j] = random_real(0x7b, 0x81); if (i % 5 == 1 && (j == 1 || j == 2)) e[j] = 0; if (i % 5 == 2 && (j == 0 || j == 3)) e[j] = 0; if (i % 7 == 3 && j == (i / 7) % 4) e[j] = 0; if (i > 290) e[j] = (i >> j & 1) ? e[j] : 0; } m = NULL; GdipCreateMatrix2(e[0], e[1], e[2], e[3], 0x41200000, 0, &m); s = GdipSetWorldTransform(gr, m); say("mat "); say_dec(s); GdipSetWorldTransform(gr2, m); say_words(e, 4); s = GdipGetLogFontW(p, gr, w1); say(" | "); say_dec(s); say_words(w1, 4); s = GdipGetLogFontW(g, gr2, w2); say(" | "); say_dec(s); say_words(w2, 4); GdipGetFontHeight(p, gr, &h1); GdipGetFontHeight(g, gr2, &h2); say(" |"); say_words(&h1, 1); say_words(&h2, 1); end_line(); GdipDeleteMatrix(m); }
    /* LOGFONT から */
    { HDC dc = CreateCompatibleDC(NULL); DWORD w[23]; static const DWORD H[] = {0, 1, 12, 0xfffffff4, 0xffffffff, 100, 0xffffff9c, 0x7fffffff, 0x80000000}; static const char *fa[] = {"Arial", "MS Gothic", "Courier", "System", "Kikizake 7e471000", "NoSuchFace", "", "@MS Gothic", "Courier New"};
      for (k = 0; k < 9; k++) for (i = 0; i < 9; i++) for (j = 0; j < 2; j++) { if (i > 4 && k > 1) continue; for (n = 0; n < 23; n++) w[n] = 0; w[0] = H[i]; w[4] = 400; w[5] = 0x01000000; if (j) for (n = 0; fa[k][n]; n++) ((U16 *)(w + 7))[n] = (U16)fa[k][n]; else for (n = 0; fa[k][n]; n++) ((char *)(w + 7))[n] = fa[k][n]; say_dec((DWORD)k); say_dec((DWORD)i); say_dec((DWORD)j); from_log(" log", dc, w, j); }
      for (i = 0; i < 12; i++) { static const DWORD wt[12] = {0, 1, 100, 500, 549, 550, 551, 600, 700, 900, 1000, 0xffffffff}; for (n = 0; n < 23; n++) w[n] = 0; w[0] = 20; w[4] = wt[i]; w[5] = (i & 1) | ((i >> 1 & 1) << 8) | ((i >> 2 & 1) << 16) | 0x01000000; ((char *)(w + 7))[0] = 'A'; ((char *)(w + 7))[1] = 'r'; ((char *)(w + 7))[2] = 'i'; ((char *)(w + 7))[3] = 'a'; ((char *)(w + 7))[4] = 'l'; w[1] = (DWORD)i * 3; w[2] = (DWORD)i * 100; say_dec((DWORD)i); from_log(" wt", dc, w, 0); }
      from_log("nulldc", NULL, w, 0); from_log("nulllog", dc, NULL, 0); from_log("nulllogw", dc, NULL, 1); from_log("baddc", (HDC)0x1234, w, 0); refused("nullout", GdipCreateFontFromLogfontA(dc, w, NULL));
      f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromDC(dc, &f)); put_ptr("fromdc", s, f); f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromDC(NULL, &f)); put_ptr("fromnull", s, f); }
    reset(); GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f); GdipDeletePrivateFontCollection(&coll); say("last"); end_line(); refused("after.del", TRY(GdipDeleteFontFamily(f)));
    GdiplusShutdown(t); gp_flush(); ExitProcess(42);
}
