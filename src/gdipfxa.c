/* GdipCreateEffect などの効果の答えと、ぼかしの画素。 */
#include "gdiplus.h"
#include "gdipbmp.h"
typedef struct { DWORD a; unsigned short b, c; unsigned char d[8]; } GUIDX;
typedef struct { float radius; int expand; } BLUR;
IMPORT DWORD WINAPI GdipCreateEffect(GUIDX guid, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteEffect(GPOBJ effect);
IMPORT DWORD WINAPI GdipGetEffectParameterSize(GPOBJ effect, DWORD *size);
IMPORT DWORD WINAPI GdipSetEffectParameters(GPOBJ effect, const void *params, DWORD size);
IMPORT DWORD WINAPI GdipGetEffectParameters(GPOBJ effect, DWORD *size, void *params);
IMPORT DWORD WINAPI GdipBitmapApplyEffect(GPOBJ bitmap, GPOBJ effect, const void *roi, BOOL aux, void **data, int *size);
int _fltused = 1;
static const GUIDX BlurId = {0x633c80a4, 0x1843, 0x482b, {0x9e, 0xf2, 0xbe, 0x28, 0x34, 0xc5, 0xfd, 0xd4}};
void entry(void) {
    DWORD token = gp_start(); GPOBJ image = 0, effect = 0; DWORD size = 0; int x, y, k;
    static const float radii[3] = {0.0f, 2.0f, 5.5f};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    say("create "); say_status(GdipCreateEffect(BlurId, &effect)); say(" "); say_dec(effect != 0); say(" "); say_status(GdipGetEffectParameterSize(effect, &size)); say(" "); say_dec(size); end_line();
    {
        BLUR got = {9, 9}; DWORD s = sizeof got;
        say("fresh "); say_status(GdipGetEffectParameters(effect, &s, &got)); say(" "); say_dec(s); say(" "); say_hex(*(DWORD *)&got.radius); say(" "); say_dec((DWORD)got.expand); end_line();
    }
    for (k = 0; k < 3; k++) {
        BLUR p = {radii[k], 0}; DWORD c = 0;
        GdipCreateBitmapFromScan0(25, 25, 0, ARGB, 0, &image);
        for (y = 0; y < 25; y++) for (x = 0; x < 25; x++) GdipBitmapSetPixel(image, x, y, x == 12 && y == 12 ? 0xffffffff : 0xff000000);
        say("set "); say_status(GdipSetEffectParameters(effect, &p, sizeof p)); say(" apply "); say_status(GdipBitmapApplyEffect(image, effect, 0, 0, 0, 0)); end_line();
        for (y = 12; y < 25; y++) {
            for (x = 12; x < 25; x++) { GdipBitmapGetPixel(image, x, y, &c); say_hex(c); say(" "); }
            end_line();
        }
        gp_flush();
    }
    say("del "); say_status(GdipDeleteEffect(effect)); say(" "); say_status(GdipDeleteEffect(0)); end_line();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
