#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCloneImage(GPOBJ image, GPOBJ *made);
static PIXEL_BYTE given[256];
static int limit(int which, int fixed, DWORD format) {
    unsigned lo = 0, hi = 0x7fffffff;
    while (lo + 1 < hi) {
        unsigned mid = lo + (hi - lo) / 2; GPOBJ image = NULL; DWORD s;
        s = which ? GdipCreateBitmapFromScan0(fixed, (int)mid, 0, format, NULL, &image) : GdipCreateBitmapFromScan0((int)mid, fixed, 0, format, NULL, &image);
        if (s == 0) { lo = mid; GdipDisposeImage(image); } else hi = mid;
    }
    return (int)lo;
}
static void sep(const char *name, int op) {
    static const int BAD[4] = {0,0,9,9}, GOOD[4] = {0,0,1,1};
    GPOBJ image = NULL, copy = NULL; BITMAPDATA d = {0,0,0,0,NULL,0}; DWORD c = 0; int i;
    for (i = 0; i < 256; i++) given[i] = 5;
    GdipCreateBitmapFromScan0(3, 3, 16, op >= 20 ? 0x00030803 : ARGB, given, &image); GdipCloneImage(image, &copy);
    SetLastError(MARK);
    say(name); say(" ");
    switch (op % 20) {
    case 0: break;
    case 1: say_status(GdipBitmapGetPixel(image, 0, 0, &c)); break;
    case 2: say_status(GdipBitmapGetPixel(image, 9, 0, &c)); break;
    case 3: say_status(GdipBitmapSetPixel(image, 9, 0, 0)); break;
    case 4: say_status(GdipBitmapLockBits(image, BAD, 1, ARGB, &d)); break;
    case 5: say_status(GdipBitmapLockBits(image, GOOD, 1, 0, &d)); break;
    case 6: say_status(GdipBitmapLockBits(image, GOOD, 0x10000, ARGB, &d)); break;
    case 7: say_status(GdipBitmapLockBits(image, GOOD, 1, ARGB, NULL)); break;
    case 8: say_status(GdipBitmapLockBits(image, GOOD, 1, 0x00101004, &d)); break;
    case 9: say_status(GdipBitmapUnlockBits(image, &d)); break;
    case 10: say_status(GdipSetImagePalette(image, given)); break;
    case 11: say_status(GdipBitmapLockBits(image, GOOD, 0, 0x00021808, &d)); say_status(GdipBitmapUnlockBits(image, &d)); break;
    case 12: say_status(GdipBitmapSetPixel(image, 1, 1, 0)); break;
    case 13: say_status(GdipSetImagePalette(image, NULL)); break;
    case 14: { static const DWORD P[3] = {0, 1, 0xff010101}; say_status(GdipSetImagePalette(image, P)); break; }
    }
    given[0] = 0; given[1] = 1; given[2] = 2; given[3] = 0xff;
    GdipBitmapGetPixel(image, 0, 0, &c); say_words(&c, 1);
    GdipBitmapGetPixel(copy, 0, 0, &c); say_words(&c, 1); end_line();
    SetLastError(MARK);
}
void entry(void) {
    DWORD token, n, len, i, pass;
    static const char OPS[] = "rwugsb";
    static const DWORD KIND[4] = {0x00030101, 0x00030803, ARGB, 0x0034400d};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (i = 0; i < 4; i++) { int a; say("limit"); 
        a = limit(0, 1, KIND[i]); say_words((DWORD*)&a, 1); a = limit(1, 1, KIND[i]); say_words((DWORD*)&a, 1);
        a = limit(0, 2, KIND[i]); say_words((DWORD*)&a, 1); a = limit(1, 1000, KIND[i]); say_words((DWORD*)&a, 1);
        a = limit(1, 0x8000, KIND[i]); say_words((DWORD*)&a, 1); a = limit(0, 0x8000, KIND[i]); say_words((DWORD*)&a, 1); end_line(); gp_flush(); }
    for (i = 0; i < 15; i++) { sep("sep", (int)i); sep("sep8", (int)i + 20); }
    for (pass = 0; pass < 2; pass++)
    for (len = 1; len < 5; len++) {
        DWORD count = 1; for (i = 0; i < len; i++) count *= 6;
        for (n = 0; n < count; n++) {
            GPOBJ image = NULL; DWORD k = n; BITMAPDATA d = {0,0,0,0,NULL,0}, e; char t[2]; DWORD c;
            static const int BAD[4] = {0,0,9,9};
            GdipCreateBitmapFromScan0(3, 3, 16, ARGB, given, &image);
            say(pass ? "Q " : "P ");
            for (i = 0; i < len; i++) {
                DWORD s = 0; t[0] = OPS[k % 6]; t[1] = 0; k /= 6; say(t);
                SetLastError(pass ? 0 : MARK);
                switch (t[0]) {
                case 'r': s = GdipBitmapLockBits(image, NULL, 1, ARGB, &d); break;
                case 'w': s = GdipBitmapLockBits(image, NULL, 2, 0x00021808, &e); if (!s) d = e; break;
                case 'u': s = GdipBitmapUnlockBits(image, &d); break;
                case 'g': s = GdipBitmapGetPixel(image, 0, 0, &c); break;
                case 's': s = GdipBitmapSetPixel(image, 0, 0, 5); break;
                case 'b': s = GdipBitmapLockBits(image, BAD, 1, ARGB, &e); break;
                }
                say_dec(s);
            }
            end_line(); GdipDisposeImage(image);
        }
    }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
