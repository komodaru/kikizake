/* ぼかしの画素。 */
#include "gdiplus.h"
#include "gdipbmp.h"
typedef struct { DWORD a; unsigned short b, c; unsigned char d[8]; } GUIDX;
typedef struct { float radius; int expand; } BLUR;
IMPORT DWORD WINAPI GdipCreateEffect(GUIDX guid, GPOBJ *made);
IMPORT DWORD WINAPI GdipSetEffectParameters(GPOBJ effect, const void *params, DWORD size);
IMPORT DWORD WINAPI GdipBitmapApplyEffect(GPOBJ bitmap, GPOBJ effect, const void *roi, BOOL aux, void **data, int *size);
int _fltused = 1;
static const GUIDX BlurId = {0x633c80a4, 0x1843, 0x482b, {0x9e, 0xf2, 0xbe, 0x28, 0x34, 0xc5, 0xfd, 0xd4}};
static DWORD seed;
static DWORD next(void) { seed = seed * 1103515245u + 12345u; return (seed >> 8) ^ (seed << 13); }
static void run(GPOBJ effect, int k, int w, int h, int format, float radius, int expand, int opaque) {
    GPOBJ image = 0; int x, y; DWORD c = 0, set, done;
    BLUR p = {radius, expand};
    seed = 1000 + k;
    GdipCreateBitmapFromScan0(w, h, 0, format, 0, &image);
    for (y = 0; y < h; y++) for (x = 0; x < w; x++) { DWORD v = next(); GdipBitmapSetPixel(image, x, y, opaque ? v | 0xff000000u : v); }
    set = GdipSetEffectParameters(effect, &p, sizeof p);
    done = GdipBitmapApplyEffect(image, effect, 0, 0, 0, 0);
    say("case "); say_dec(k); say(" "); say_status(set); say(" "); say_status(done); end_line();
    for (y = 0; y < h; y++) {
        for (x = 0; x < w; x++) { GdipBitmapGetPixel(image, x, y, &c); say_hex(c); say(" "); }
        end_line();
        gp_flush();
    }
    GdipDisposeImage(image);
}
void entry(void) {
    DWORD token = gp_start(); GPOBJ effect = 0; int k = 0, e;
    static const float radii[] = {0.5f, 1.0f, 1.5f, 2.0f, 2.7f, 3.0f, 5.0f, 9.0f, 15.0f, 19.5f, 20.0f, 33.0f, 64.0f, 255.0f};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateEffect(BlurId, &effect);
    for (e = 0; e < 2; e++) {
        int i;
        for (i = 0; i < 14; i++) run(effect, k++, 13, 9, ARGB, radii[i], e, 1);
    }
    run(effect, k++, 40, 3, ARGB, 5.0f, 0, 1);
    run(effect, k++, 3, 40, ARGB, 5.0f, 0, 1);
    run(effect, k++, 13, 9, ARGB, 3.0f, 0, 0);
    run(effect, k++, 13, 9, ARGB, 3.0f, 1, 0);
    run(effect, k++, 13, 9, 0x22009, 3.0f, 0, 1);
    run(effect, k++, 13, 9, 0xe200b, 3.0f, 0, 0);
    run(effect, k++, 13, 9, 0x21808, 3.0f, 0, 1);
    run(effect, k++, 1, 1, ARGB, 3.0f, 0, 1);
    run(effect, k++, 2, 5, ARGB, 30.0f, 0, 1);
    run(effect, k++, 100, 2, ARGB, 45.0f, 0, 1);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
