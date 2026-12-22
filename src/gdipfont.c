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


    reset(); GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f);
    bmp = new_bitmap(16, 16, 0x26200a); GdipBitmapSetResolution(bmp, 0x42c00000, 0x42c00000); GdipGetImageGraphicsContext(bmp, &gr);
    { static REAL half[721]; DWORD q; p = NULL; GdipCreateFont(f, 0x41a00000, 0, 2, &p); g = NULL; GdipCreateFont(f, 0x41345678, 0, 3, &g);
      for (q = 1; q < 720; q++) { DWORD e2 = 0, v = q; while (v >= 2) { v >>= 1; e2++; } half[q] = ((126 + e2) << 23) | ((q << (23 - e2)) & 0x7fffff); }
      for (i = 1; i < 720; i++) { REAL e[6]; DWORD w1[23], w2[23]; m = NULL; GdipCreateMatrix(&m); GdipRotateMatrix(m, half[i], 0); GdipGetMatrixElements(m, e); GdipSetWorldTransform(gr, m); GdipGetLogFontW(p, gr, w1); GdipGetLogFontW(g, gr, w2); say("half "); say_hex(half[i]); say_words(e, 4); say_words(w1, 4); say_words(w2, 4); end_line(); GdipDeleteMatrix(m); } }
    /* 参照の数: N 名前から, L 一覧から, C 写し, F 書体, G 書体の族, D 消す, K 集まりを消す, X 書体を消す */
    { static const char *ops[] = {"D", "DD", "LD", "LDD", "CDD", "CDDD", "CCDDD", "CCDDDD", "NDD", "NDDD", "FDD", "FDDD", "FGDD", "FGDDD", "FXDD", "GDD", "K", "NK", "CK", "FK", "CDK", "LLDD", "LLDDD", "NNNDDDDD", "DN", "DDN", "DDL", "FGGDDDD"};
      for (i = 0; i < 28; i++) { const char *o = ops[i]; REAL z = 0; U16 em = 0; int dead = 0; reset(); GdipNewPrivateFontCollection(&coll); GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f); p = NULL; say("ref "); say(o); say(":");
        for (; *o; o++) { g = (GPOBJ)UNSET; s = 99; n = -1; say(" "); if (*o == 'N') s = TRY(GdipCreateFontFamilyFromName(KIKI, coll, &g)); if (*o == 'L') s = TRY(GdipGetFontCollectionFamilyList(coll, 1, &g, &n)); if (*o == 'C') s = TRY(GdipCloneFontFamily(f, &g)); if (*o == 'F' || *o == 'G') { if (p == NULL) GdipCreateFont(f, ONE, 0, 2, &p); s = TRY(GdipGetFontSize(p, &z)); } if (*o == 'G') s = TRY(GdipGetFamily(p, &g)); if (*o == 'X') s = TRY(GdipDeleteFont(p)); if (*o == 'D') s = dead ? 77 : TRY(GdipDeleteFontFamily(f)); if (*o == 'K') s = TRY(GdipDeletePrivateFontCollection(&coll)); say_dec(s); say(g == (GPOBJ)UNSET ? "-" : g == f ? "s" : g == NULL ? "0" : "o"); s = GdipGetEmHeight(f, 0, &em); say("/"); say_dec(s); if (s) dead = 1; if (p) { REAL y = 0; say("f"); say_dec(TRY(GdipGetFontHeightGivenDPI(p, ONE, &y))); } }
        end_line(); } }
    { f = NULL; GdipCreateFontFamilyFromName(u"MS Gothic", NULL, &f); for (i = 0; i < 5; i++) { refused("msdel", TRY(GdipDeleteFontFamily(f))); metrics(" m", f, 0); } g = NULL; GdipCreateFontFamilyFromName(u"MS Gothic", NULL, &g); refused("ms.same", f == g); }
    { static const DWORD upms[] = {0, 1, 15, 16, 17, 256, 1000, 2048, 16383, 16384, 16385, 32767, 32768, 65535, 16384, 15, 16}; for (i = 0; i < 17; i++) { reset(); u16put(table("head") + 18, upms[i]); GdipNewPrivateFontCollection(&coll); s = GdipPrivateAddMemoryFont(coll, work, sizeof FONT_OS2); say_dec(upms[i]); say(" upm="); say_dec(s); n = -1; GdipGetFontCollectionFamilyCount(coll, &n); say_words((DWORD *)&n, 1); f = NULL; say(" "); say_dec(GdipCreateFontFamilyFromName(KIKI, coll, &f)); if (f) { U16 e = 0; GdipGetEmHeight(f, 0, &e); say(" "); say_dec(e); } GdipDeletePrivateFontCollection(&coll); end_line(); } }
    for (n = 0; n < 2; n++) for (i = 1; i < 16; i++) for (k = 0; k < 2; k++) { static const unsigned char *FF[4] = {FACE0, FACE1, FACE2, FACE3}; static const DWORD LL[4] = {sizeof FACE0, sizeof FACE1, sizeof FACE2, sizeof FACE3}; static U16 nm[] = u"Sake Set XX"; char c1 = (char)('A' + i), c2 = (char)('a' + k); nm[9] = (U16)c1; nm[10] = (U16)c2;
        GdipNewPrivateFontCollection(&coll); say("set "); say_dec((DWORD)i); say(" "); say_dec((DWORD)k); end_line();
        for (j = 0; j < 4; j++) { int q = k ? 3 - j : j; if (i >> q & 1) { DWORD z; for (z = 0; z < LL[q]; z++) work[z] = FF[q][z]; for (z = 0; z + 3 < LL[q]; z++) { if (work[z] == 'X' && work[z + 1] == 'X') { work[z] = (unsigned char)c1; work[z + 1] = (unsigned char)c2; } if (work[z] == 0 && work[z + 1] == 'X' && work[z + 2] == 0 && work[z + 3] == 'X') { work[z + 1] = (unsigned char)c1; work[z + 3] = (unsigned char)c2; } } GdipPrivateAddMemoryFont(coll, work, (int)LL[q]); } }
        { int c = -1; GdipGetFontCollectionFamilyCount(coll, &c); refused("n", (DWORD)c); } f = NULL; GdipCreateFontFamilyFromName(nm, coll, &f); if (f) for (j = 0; j < 4; j++) metrics(" m", f, j); GdipDeletePrivateFontCollection(&coll); }
    { HDC dc = CreateCompatibleDC(NULL); static DWORD w[23]; refused("nullout", TRY(GdipCreateFontFromLogfontA(dc, w, NULL))); refused("nulloutw", TRY(GdipCreateFontFromLogfontW(dc, w, NULL))); refused("nulldcout", TRY(GdipCreateFontFromLogfontW(NULL, w, NULL)));  f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromDC(dc, &f)); put_ptr("fromdc", s, f); f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromDC(NULL, &f)); put_ptr("fromnull", s, f); f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromLogfontW(NULL, w, &f)); put_ptr("nulldc", s, f); }
    say("done"); end_line(); ExitProcess(42);
}
