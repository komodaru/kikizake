/* AddPathString の点。 */
#include "gdiplus.h"
#include "gdipfam.h"
int _fltused;
IMPORT DWORD WINAPI GdipCreatePath(int fill, GPOBJ *path);
IMPORT DWORD WINAPI GdipDeletePath(GPOBJ path);
IMPORT DWORD WINAPI GdipAddPathString(GPOBJ path, const U16 *text, int length, GPOBJ family, int style, float size, const float *rect, GPOBJ format);
IMPORT DWORD WINAPI GdipGetPointCount(GPOBJ path, int *count);
IMPORT DWORD WINAPI GdipGetPathPoints(GPOBJ path, float *points, int count);
IMPORT DWORD WINAPI GdipGetPathTypes(GPOBJ path, unsigned char *types, int count);
static void run(const char *name, GPOBJ family, const U16 *text, int style, float size, float x, float y, float w, float h) {
    GPOBJ path = 0; static float pts[2000]; static unsigned char types[1000]; int n = 0, i; float rect[4] = {x, y, w, h};
    GdipCreatePath(0, &path);
    SetLastError(MARK); say(name); say(" "); say_status(GdipAddPathString(path, text, -1, family, style, size, rect, 0));
    GdipGetPointCount(path, &n); say(" "); say_dec(n); end_line();
    if (n > 0 && n <= 400) {
        GdipGetPathPoints(path, pts, n); GdipGetPathTypes(path, types, n);
        for (i = 0; i < n; i++) { say("q "); say_words((const DWORD *)&pts[i * 2], 2); say(" "); say_dec(types[i]); end_line(); }
    }
    GdipDeletePath(path); gp_flush();
}
void entry(void) {
    DWORD token = gp_start();
    GPOBJ gothic = 0;
    static const U16 NAME[] = u"MS Gothic", A[] = u"A", O[] = u"O", KA[] = {0x3042, 0}, SP[] = u"A i", NL[] = u"i\ni";
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateFontFamilyFromName(NAME, 0, &gothic);
    run("o256", gothic, O, 0, 256, 0, 0, 0, 0);
    run("ka256", gothic, KA, 0, 256, 0, 0, 0, 0);
    run("sp256", gothic, SP, 0, 256, 0, 0, 0, 0);
    run("nl256", gothic, NL, 0, 256, 0, 0, 0, 0);
    run("rect", gothic, A, 0, 256, 5, 7, 1000, 1000);
    run("narrow", gothic, SP, 0, 256, 0, 0, 300, 1000);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
