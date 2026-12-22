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
IMPORT DWORD WINAPI GetUserDefaultLCID(void); IMPORT DWORD WINAPI GetSystemDefaultLCID(void); IMPORT DWORD WINAPI GetThreadLocale(void); IMPORT DWORD WINAPI GetUserDefaultUILanguage(void); IMPORT UINT WINAPI GetACP(void);
IMPORT HANDLE WINAPI GetModuleHandleA(LPCSTR); IMPORT BOOL WINAPI VirtualProtect(void *, DWORD, DWORD, DWORD *);
static void rename_face(DWORD c) { /* 名前の表の「Kikizake 7」の 7 を替える */
    DWORD i; for (i = 0; i + 1 < sizeof FONT_OS2; i++) { if (work[i] == '7' && work[i + 1] == 'e') work[i] = (unsigned char)c; if (work[i] == 0 && work[i + 1] == '7' && work[i + 2] == 0 && work[i + 3] == 'e') work[i + 1] = (unsigned char)c; }
}
static void variant(int bold, int italic, DWORD asc) { DWORD os2; reset(); os2 = table("OS/2"); u16put(os2 + 62, (bold ? 0x20u : 0) | (italic ? 1u : 0) | (bold || italic ? 0 : 0x40u)); u16put(os2 + 4, bold ? 700 : 400); u16put(table("head") + 44, (bold ? 1u : 0) | (italic ? 2u : 0)); u16put(os2 + 74, asc); u16put(os2 + 76, 10); u16put(table("hhea") + 4, 1); u16put(table("hhea") + 6, 0); u16put(table("hhea") + 8, 0); }
static void from_log(const char *n, HDC dc, const DWORD *w, int wide) {
    GPOBJ font = (GPOBJ)UNSET, fam = NULL; DWORD s = TRY(wide ? GdipCreateFontFromLogfontW(dc, w, &font) : GdipCreateFontFromLogfontA(dc, w, &font));
    put_ptr(n, s, font);
    if (s == 0) { int st = 0, u = 0; REAL z = 0; GdipGetFontStyle(font, &st); GdipGetFontUnit(font, &u); GdipGetFontSize(font, &z); say("  "); say_hex((DWORD)st); say_hex((DWORD)u); say(" "); say_hex(z); end_line(); GdipGetFamily(font, &fam); name_of("  n", fam, 0); }
}
static unsigned char pool[600000]; static DWORD pool_used;
static void settle(DWORD n) { DWORD z, sum = 0, h = table("head"), nm; n = (n + 3) & ~3u; for (nm = 0; nm < work[5]; nm++) { unsigned char *r = work + 12 + 16 * nm; DWORD o = ((DWORD)r[8] << 24) | ((DWORD)r[9] << 16) | ((DWORD)r[10] << 8) | r[11], l = ((DWORD)r[13] << 16) | ((DWORD)r[14] << 8) | r[15], c = 0; if (o == h) for (z = 0; z < 4; z++) work[h + 8 + z] = 0; for (z = 0; z < l; z += 4) c += ((DWORD)work[o + z] << 24) | ((DWORD)work[o + z + 1] << 16) | ((DWORD)work[o + z + 2] << 8) | work[o + z + 3]; r[4] = (unsigned char)(c >> 24); r[5] = (unsigned char)(c >> 16); r[6] = (unsigned char)(c >> 8); r[7] = (unsigned char)c; }
    for (z = 0; z < n; z += 4) sum += ((DWORD)work[z] << 24) | ((DWORD)work[z + 1] << 16) | ((DWORD)work[z + 2] << 8) | work[z + 3]; sum = 0xb1b0afbau - sum; work[h + 8] = (unsigned char)(sum >> 24); work[h + 9] = (unsigned char)(sum >> 16); work[h + 10] = (unsigned char)(sum >> 8); work[h + 11] = (unsigned char)sum; }
static const void *keep(DWORD n) { settle(n); unsigned char *r = pool + pool_used; DWORD z; for (z = 0; z < n; z++) r[z] = work[z]; pool_used += (n + 15) & ~15u; return r; }
static DWORD WINAPI japanese(void) { return 0x411; }
void entry(void) {
    GPOBJ coll, f, g, p, bmp, gr, bmp2, gr2, m; int n, i, j, k; DWORD s, t; GPOBJ list[8];
    out = GetStdHandle(STD_OUTPUT_HANDLE); AddVectoredExceptionHandler(1, (void *)caught);
    t = gp_start(); reset();



    say("lcid "); say_hex(GetUserDefaultLCID()); say(" "); say_hex(GetUserDefaultUILanguage()); say(" "); say_hex(GetSystemDefaultLCID()); say(" "); say_hex(GetThreadLocale()); say(" "); say_dec(GetACP()); end_line();

    { unsigned char *mod = (unsigned char *)GetModuleHandleA("gdiplus.dll"); DWORD pe = *(DWORD *)(mod + 0x3c), imp = *(DWORD *)(mod + pe + 0x80), dl = *(DWORD *)(mod + pe + 0xe0); (void)dl;
      f = NULL; GdipCreateFontFamilyFromName(u"MS Gothic", NULL, &f); name_of("before", f, 0);
      for (; *(DWORD *)(mod + imp + 12); imp += 20) { const char *dll = (const char *)mod + *(DWORD *)(mod + imp + 12); DWORD *nt = (DWORD *)(mod + *(DWORD *)(mod + imp)), *at = (DWORD *)(mod + *(DWORD *)(mod + imp + 16)); for (; *nt; nt++, at++) { const char *q; int hit = 0; if (*nt >> 31) continue; q = (const char *)mod + *nt + 2; for (j = 0; q[j]; j++) if ((q[j] == 'L' && q[j + 1] == 'a' && q[j + 2] == 'n' && q[j + 3] == 'g') || (q[j] == 'L' && q[j + 1] == 'C' && q[j + 2] == 'I') || (q[j] == 'L' && q[j + 1] == 'o' && q[j + 2] == 'c' && q[j + 3] == 'a' && q[j + 4] == 'l' && q[j + 5] == 'e') || (q[j] == 'A' && q[j + 1] == 'C' && q[j + 2] == 'P') || (q[j]=='C'&&q[j+1]=='o'&&q[j+2]=='m'&&q[j+3]=='p')) hit = 1; if (hit) { say("import "); say(dll); say(" "); say(q); end_line(); if (q[0] == 'G' && q[3] != 'A') { DWORD old; int L = 0; while (q[L]) L++; if (q[L - 1] == 'D' || q[L - 1] == 'e') { VirtualProtect(at, 4, 0x40, &old); *at = (DWORD)(void *)japanese; g = NULL; GdipCreateFontFamilyFromName(u"MS Gothic", NULL, &g); name_of("  patched", g, 0); } } } } } }
    { typedef DWORD(WINAPI *FN)(void); (void)(FN)0; }
    { DWORD c; GdipNewPrivateFontCollection(&coll); for (c = 0x7e; c >= 0x20; c--) { reset(); rename_face(c); GdipPrivateAddMemoryFont(coll, keep(sizeof FONT_OS2), sizeof FONT_OS2); } n = -1; { static GPOBJ big[200]; GdipGetFontCollectionFamilyCount(coll, &n); val("order", 0, (DWORD)n); GdipGetFontCollectionFamilyList(coll, 200, big, &n); say("order:"); for (i = 0; i < n; i++) { U16 nm[40]; GdipGetFamilyName(big[i], nm, 0); say(" "); say_hex(nm[9]); } end_line(); } }
    /* 同じ種類を重ねる */
    for (k = 0; k < 2; k++) { GdipNewPrivateFontCollection(&coll); variant(0, 0, k ? 150 : 100); GdipPrivateAddMemoryFont(coll, keep(sizeof FONT_OS2), sizeof FONT_OS2); f = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &f); metrics("dup1", f, 0); variant(0, 0, k ? 100 : 150); GdipPrivateAddMemoryFont(coll, keep(sizeof FONT_OS2), sizeof FONT_OS2); metrics("dup2", f, 0); g = NULL; GdipCreateFontFamilyFromName(KIKI, coll, &g); metrics("dup3", g, 0); refused("dupsame", f == g); variant(1, 0, 200); GdipPrivateAddMemoryFont(coll, keep(sizeof FONT_OS2), sizeof FONT_OS2); metrics("dup4", f, 1); }
    /* 名前の順 */
    GdipNewPrivateFontCollection(&coll); { static const char order[] = "9z4aB"; for (i = 0; i < 5; i++) { reset(); rename_face((DWORD)order[i]); refused("ren", GdipPrivateAddMemoryFont(coll, keep(sizeof FONT_OS2), sizeof FONT_OS2)); } }
    n = -1; GdipGetFontCollectionFamilyCount(coll, &n); val("ren.count", 0, (DWORD)n); GdipGetFontCollectionFamilyList(coll, 8, list, &n); for (i = 0; i < n; i++) name_of("ren.n", list[i], 0);
    for (n = 0; n < 2; n++) for (i = 1; i < 16; i++) for (k = 0; k < 2; k++) { static const unsigned char *FF[4] = {FACE0, FACE1, FACE2, FACE3}; static const DWORD LL[4] = {sizeof FACE0, sizeof FACE1, sizeof FACE2, sizeof FACE3}; static U16 nm[] = u"Sake Set XX"; char c1 = (char)('A' + i), c2 = (char)('a' + k); nm[9] = (U16)c1; nm[10] = (U16)c2;
        GdipNewPrivateFontCollection(&coll); say("set "); say_dec((DWORD)i); say(" "); say_dec((DWORD)k); end_line();
        for (j = 0; j < 4; j++) { int q = k ? 3 - j : j; if (i >> q & 1) { DWORD z; for (z = 0; z < LL[q]; z++) work[z] = FF[q][z]; for (z = 0; z + 3 < LL[q]; z++) { if (work[z] == 'X' && work[z + 1] == 'X') { work[z] = (unsigned char)c1; work[z + 1] = (unsigned char)c2; } if (work[z] == 0 && work[z + 1] == 'X' && work[z + 2] == 0 && work[z + 3] == 'X') { work[z + 1] = (unsigned char)c1; work[z + 3] = (unsigned char)c2; } } refused("a", GdipPrivateAddMemoryFont(coll, keep(LL[q]), (int)LL[q])); } }
        { int c = -1; GdipGetFontCollectionFamilyCount(coll, &c); refused("n", (DWORD)c); } f = NULL; GdipCreateFontFamilyFromName(nm, coll, &f); if (f) for (j = 0; j < 4; j++) metrics(" m", f, j); GdipDeletePrivateFontCollection(&coll); }
    { HDC dc = CreateCompatibleDC(NULL); static DWORD w[23]; refused("nullout", TRY(GdipCreateFontFromLogfontA(dc, w, NULL))); refused("nulloutw", TRY(GdipCreateFontFromLogfontW(dc, w, NULL))); refused("nulldcout", TRY(GdipCreateFontFromLogfontW(NULL, w, NULL)));  f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromDC(dc, &f)); put_ptr("fromdc", s, f); f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromDC(NULL, &f)); put_ptr("fromnull", s, f); f = (GPOBJ)UNSET; s = TRY(GdipCreateFontFromLogfontW(NULL, w, &f)); put_ptr("nulldc", s, f); }
    say("done"); end_line(); ExitProcess(42);
}
