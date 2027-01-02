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
IMPORT DWORD WINAPI GdipStringFormatGetGenericTypographic(GPOBJ *format);
IMPORT DWORD WINAPI GdipCreateStringFormat(int flags, unsigned short language, GPOBJ *format);
IMPORT DWORD WINAPI GdipSetStringFormatAlign(GPOBJ format, int align);
IMPORT DWORD WINAPI GdipSetStringFormatLineAlign(GPOBJ format, int align);
static GPOBJ fmt;
static void run(const char *name, GPOBJ family, const U16 *text, int style, float size, float x, float y, float w, float h) {
    GPOBJ path = 0; static float pts[2000]; static unsigned char types[1000]; int n = 0, i; float rect[4] = {x, y, w, h};
    GdipCreatePath(0, &path);
    SetLastError(MARK); say(name); say(" "); say_status(GdipAddPathString(path, text, -1, family, style, size, rect, fmt));
    GdipGetPointCount(path, &n); say(" "); say_dec(n); end_line();
    if (n > 0 && n <= 400) {
        GdipGetPathPoints(path, pts, n); GdipGetPathTypes(path, types, n);
        for (i = 0; i < n; i++) { say("q "); say_words((const DWORD *)&pts[i * 2], 2); say(" "); say_dec(types[i]); end_line(); }
    }
    GdipDeletePath(path); gp_flush();
}
void entry(void) {
    DWORD token = gp_start();
    GPOBJ gothic = 0, arial = 0, typo = 0, center = 0;
    static const U16 NAME[] = u"MS Gothic", ARIAL[] = u"Arial", A[] = u"A", O[] = u"o", AV[] = u"AV";
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateFontFamilyFromName(NAME, 0, &gothic);
    GdipCreateFontFamilyFromName(ARIAL, 0, &arial);
    GdipStringFormatGetGenericTypographic(&typo);
    GdipCreateStringFormat(0, 0, &center); GdipSetStringFormatAlign(center, 1); GdipSetStringFormatLineAlign(center, 1);
    run("ar", arial, A, 0, 2048, 0, 0, 0, 0);
    run("av", arial, AV, 0, 2048, 0, 0, 0, 0);
    run("aro", arial, O, 0, 2048, 0, 0, 0, 0);
    run("ar100", arial, A, 0, 100, 0, 0, 0, 0);
    run("g1007", gothic, A, 0, 100.7f, 0, 0, 0, 0);
    run("frac", gothic, A, 0, 256, 3.3f, 7.7f, 0, 0);
    run("bold", gothic, A, 1, 256, 0, 0, 0, 0);
    run("arb", arial, A, 1, 2048, 0, 0, 0, 0);
    fmt = typo;
    run("typo", gothic, A, 0, 256, 0, 0, 0, 0);
    run("typoar", arial, AV, 0, 2048, 0, 0, 0, 0);
    fmt = center;
    run("center", gothic, A, 0, 256, 0, 0, 1000, 1000);
    run("centerpt", gothic, A, 0, 256, 500, 500, 0, 0);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(0);
}
