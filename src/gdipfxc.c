/* ぼかしの画素。 */
#include "gdiplus.h"
#include "gdipbmp.h"
typedef struct { DWORD a; unsigned short b, c; unsigned char d[8]; } GUIDX;
typedef struct { float radius; int expand; } BLUR;
IMPORT DWORD WINAPI GdipCreateEffect(GUIDX guid, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteEffect(GPOBJ effect);
IMPORT DWORD WINAPI GdipGetEffectParameterSize(GPOBJ effect, DWORD *size);
IMPORT DWORD WINAPI GdipGetEffectParameters(GPOBJ effect, DWORD *size, void *params);
IMPORT DWORD WINAPI GdipSetEffectParameters(GPOBJ effect, const void *params, DWORD size);
IMPORT DWORD WINAPI GdipBitmapApplyEffect(GPOBJ bitmap, GPOBJ effect, const void *roi, BOOL aux, void **data, int *size);
int _fltused = 1;
static const GUIDX BlurId = {0x633c80a4, 0x1843, 0x482b, {0x9e, 0xf2, 0xbe, 0x28, 0x34, 0xc5, 0xfd, 0xd4}};
typedef struct { LONG left, top, right, bottom; } BOX;
static DWORD seed;
static DWORD next(void) { seed = seed * 1103515245u + 12345u; return (seed >> 8) ^ (seed << 13); }
static void status(const char *name, DWORD s) { say(name); say(" "); say_status(s); end_line(); gp_flush(); }
static void get(GPOBJ effect, const char *name, DWORD size) {
    BLUR got = {9, 9}; DWORD s = size, st;
    st = GdipGetEffectParameters(effect, &s, &got);
    say(name); say(" "); say_status(st); say(" "); say_dec(s); say(" "); say_hex(*(DWORD *)&got.radius); say(" "); say_dec((DWORD)got.expand); end_line(); gp_flush();
}
static void set(GPOBJ effect, const char *name, float radius, int expand, DWORD size) {
    BLUR p = {radius, expand};
    status(name, GdipSetEffectParameters(effect, &p, size));
}
static DWORD memory[40 * 12];
static void shaped(GPOBJ effect, int k, int format, int stride, int roi) {
    GPOBJ image = 0; int x, y; DWORD c = 0, done; BOX box = {5, 1, 9, 9};
    seed = 1000 + k;
    GdipCreateBitmapFromScan0(13, 9, stride, format, stride ? (void *)(stride < 0 ? memory + 20 * 8 : memory) : 0, &image);
    for (y = 0; y < 9; y++) for (x = 0; x < 13; x++) GdipBitmapSetPixel(image, x, y, next() | 0xff000000u);
    done = GdipBitmapApplyEffect(image, effect, roi ? &box : 0, 0, 0, 0);
    say("case "); say_dec(k); say(" "); say_status(done); end_line();
    for (y = 0; y < 9; y++) {
        for (x = 0; x < 13; x++) { GdipBitmapGetPixel(image, x, y, &c); say_hex(c); say(" "); }
        end_line(); gp_flush();
    }
    GdipDisposeImage(image);
}
static void region(GPOBJ effect, int k, int l, int t, int r, int b) {
    GPOBJ image = 0; int x, y; DWORD c = 0, done; BOX box = {l, t, r, b};
    seed = 1000 + k;
    GdipCreateBitmapFromScan0(13, 9, 0, ARGB, 0, &image);
    for (y = 0; y < 9; y++) for (x = 0; x < 13; x++) GdipBitmapSetPixel(image, x, y, next() | 0xff000000u);
    done = GdipBitmapApplyEffect(image, effect, &box, 0, 0, 0);
    say("case "); say_dec(k); say(" "); say_status(done); end_line();
    for (y = 0; y < 9; y++) {
        for (x = 0; x < 13; x++) { GdipBitmapGetPixel(image, x, y, &c); say_hex(c); say(" "); }
        end_line(); gp_flush();
    }
    GdipDisposeImage(image);
}
void entry(void) {
    DWORD token = gp_start(); GPOBJ effect = 0, image = 0, bad = 0; DWORD size = 99; void *data = 0; int len = 0;
    static const GUIDX NoId = {0x12345678, 0, 0, {0}};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    status("create-null", GdipCreateEffect(BlurId, 0));
    status("create-unknown", GdipCreateEffect(NoId, &bad));
    GdipCreateEffect(BlurId, &effect);
    status("size-null-effect", GdipGetEffectParameterSize(0, &size));
    status("size-null-out", GdipGetEffectParameterSize(effect, 0));
    status("get-null-effect", GdipGetEffectParameters(0, &size, &size));
    status("get-null-size", GdipGetEffectParameters(effect, 0, &size));
    status("get-null-out", GdipGetEffectParameters(effect, &size, 0));
    get(effect, "get-short", 4);
    get(effect, "get-long", 12);
    status("set-null-effect", GdipSetEffectParameters(0, &size, 8));
    status("set-null", GdipSetEffectParameters(effect, 0, 8));
    set(effect, "set-short", 3.0f, 0, 4); get(effect, "after", 8);
    set(effect, "set-long", 3.0f, 0, 12); get(effect, "after", 8);
    set(effect, "set-neg", -1.0f, 0, 8); get(effect, "after", 8);
    set(effect, "set-255", 255.0f, 0, 8); get(effect, "after", 8);
    set(effect, "set-256", 256.0f, 0, 8); get(effect, "after", 8);
    set(effect, "set-over", 256.5f, 0, 8); get(effect, "after", 8);
    {
        DWORD nan = 0x7fc00000; BLUR p; *(DWORD *)&p.radius = nan; p.expand = 0;
        status("set-nan", GdipSetEffectParameters(effect, &p, 8)); get(effect, "after", 8);
    }
    set(effect, "set-expand7", 2.0f, 7, 8); get(effect, "after", 8);
    GdipCreateBitmapFromScan0(4, 4, 0, ARGB, 0, &image);
    status("apply-null-image", GdipBitmapApplyEffect(0, effect, 0, 0, 0, 0));
    status("apply-aux", GdipBitmapApplyEffect(image, effect, 0, 1, &data, &len));
    say("aux "); say_dec(data != 0); say(" "); say_dec((DWORD)len); end_line();
    {
        BOX empty = {2, 2, 2, 2}, outside = {10, 10, 20, 20}, inverted = {3, 3, 1, 1};
        status("apply-empty", GdipBitmapApplyEffect(image, effect, &empty, 0, 0, 0));
        status("apply-outside", GdipBitmapApplyEffect(image, effect, &outside, 0, 0, 0));
        status("apply-inverted", GdipBitmapApplyEffect(image, effect, &inverted, 0, 0, 0));
    }
    set(effect, "set", 3.0f, 0, 8);
    region(effect, 0, 0, 0, 13, 9);
    region(effect, 1, 2, 2, 11, 7);
    region(effect, 2, 5, 1, 9, 9);
    region(effect, 3, -3, -3, 6, 5);
    region(effect, 4, 7, 4, 30, 30);
    set(effect, "set", 3.0f, 1, 8);
    region(effect, 5, 2, 2, 11, 7);
    set(effect, "set", 25.0f, 0, 8);
    region(effect, 6, 2, 2, 11, 7);
    set(effect, "set", 3.0f, 0, 8);
    shaped(effect, 7, 0x21808, 0, 1);
    shaped(effect, 8, 0xe200b, 0, 1);
    shaped(effect, 9, ARGB, 80, 0);
    shaped(effect, 10, ARGB, 80, 1);
    shaped(effect, 11, ARGB, -80, 0);
    shaped(effect, 12, 0x21808, 80, 0);
    shaped(effect, 13, 0x22009, 0, 1);
    region(effect, 14, 2, 2, 2, 2);
    region(effect, 15, 20, 20, 30, 30);
    region(effect, 16, 9, 7, 3, 1);
    {
        int y, x; DWORD c = 0;
        GPOBJ image = 0;
        seed = 1017;
        GdipCreateBitmapFromScan0(3, 30, 20, ARGB, (void *)memory, &image);
        for (y = 0; y < 30; y++) for (x = 0; x < 3; x++) GdipBitmapSetPixel(image, x, y, next() | 0xff000000u);
        status("tall", GdipBitmapApplyEffect(image, effect, 0, 0, 0, 0));
        say("case 17 0"); end_line();
        for (y = 0; y < 30; y++) { for (x = 0; x < 3; x++) { GdipBitmapGetPixel(image, x, y, &c); say_hex(c); say(" "); } end_line(); gp_flush(); }
    }
    status("del", GdipDeleteEffect(effect));
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
