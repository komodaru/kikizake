/*
 * GDI+ の描く先 (GpGraphics) を作る・消す関数と、描き方の設定の読み書き、描く先を通した領域の問い合わせを測る。
 *
 * 絵からは色の並びごと、DC からは種類ごとに作る。設定は番号の範囲の外まで書き、書いた後の値を読み戻す。
 */
#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdi.h"

IMPORT DWORD WINAPI GdipCreateFromHDC(HDC dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFromHWND(void *window, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ graphics);
IMPORT DWORD WINAPI GdipFlush(GPOBJ graphics, int intention);
IMPORT DWORD WINAPI GdipSetRenderingOrigin(GPOBJ graphics, int x, int y);
IMPORT DWORD WINAPI GdipGetRenderingOrigin(GPOBJ graphics, int *x, int *y);
IMPORT DWORD WINAPI GdipSetCompositingQuality(GPOBJ graphics, int value);
IMPORT DWORD WINAPI GdipGetCompositingQuality(GPOBJ graphics, int *value);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ graphics, int value);
IMPORT DWORD WINAPI GdipGetInterpolationMode(GPOBJ graphics, int *value);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ graphics, int value);
IMPORT DWORD WINAPI GdipGetSmoothingMode(GPOBJ graphics, int *value);
IMPORT DWORD WINAPI GdipSetTextRenderingHint(GPOBJ graphics, int value);
IMPORT DWORD WINAPI GdipGetTextRenderingHint(GPOBJ graphics, int *value);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ graphics, int value);
IMPORT DWORD WINAPI GdipGetPageUnit(GPOBJ graphics, int *value);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ graphics, REAL scale);
IMPORT DWORD WINAPI GdipGetPageScale(GPOBJ graphics, REAL *scale);
IMPORT DWORD WINAPI GdipCreateRegion(GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateRegionRect(const REAL *rect, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteRegion(GPOBJ region);
IMPORT DWORD WINAPI GdipIsEmptyRegion(GPOBJ region, GPOBJ graphics, BOOL *empty);
IMPORT DWORD WINAPI GdipGetRegionBounds(GPOBJ region, GPOBJ graphics, REAL *rect);
IMPORT DWORD WINAPI GdipGetRegionBoundsI(GPOBJ region, GPOBJ graphics, int *rect);
IMPORT DWORD WINAPI GdipCreateBitmapFromGraphics(int width, int height, GPOBJ graphics, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);

IMPORT LPVOID WINAPI AddVectoredExceptionHandler(DWORD first, LPVOID handler);
typedef DWORD(WINAPI *SETTER)(GPOBJ graphics, int value);
typedef DWORD(WINAPI *GETTER)(GPOBJ graphics, int *value);
typedef struct {
    const char *name;
    SETTER set;
    GETTER get;
} SETTING;

static const SETTING SETTINGS[5] = {
    {"composite", GdipSetCompositingQuality, GdipGetCompositingQuality},
    {"interpolate", GdipSetInterpolationMode, GdipGetInterpolationMode},
    {"smooth", GdipSetSmoothingMode, GdipGetSmoothingMode},
    {"hint", GdipSetTextRenderingHint, GdipGetTextRenderingHint},
    {"unit", GdipSetPageUnit, GdipGetPageUnit},
};


static void *jb[5];
static long WINAPI caught(void *p) { __builtin_longjmp(jb, 1); }
#define TRY(name, call) do { say(name); say("="); if (__builtin_setjmp(jb) == 0) { say_status(call); } else { say("crash"); SetLastError(MARK);} end_line(); } while (0)
void entry(void) {
    DWORD i; int v; GPOBJ image, g = NULL, r = NULL;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    gp_start(); image = new_bitmap(4, 4, PARGB); GdipGetImageGraphicsContext(image, &g); GdipCreateRegion(&r);
    AddVectoredExceptionHandler(1, caught);
    for (i = 0; i < 5; i++) { TRY(SETTINGS[i].name, SETTINGS[i].get(g, NULL)); TRY(" both", SETTINGS[i].get(NULL, NULL)); }
    TRY("scale", GdipGetPageScale(g, NULL)); TRY("scale both", GdipGetPageScale(NULL, NULL));
    TRY("ox", GdipGetRenderingOrigin(g, NULL, &v)); TRY("oy", GdipGetRenderingOrigin(g, &v, NULL)); TRY("onull", GdipGetRenderingOrigin(NULL, &v, &v));
    TRY("empty", GdipIsEmptyRegion(r, g, NULL)); TRY("bounds", GdipGetRegionBounds(r, g, NULL)); TRY("boundsi", GdipGetRegionBoundsI(r, g, NULL));
    TRY("hnull", GdipCreateFromHDC((HDC)0x1234, &g)); say_words((DWORD *)&g, 1); end_line();
    ExitProcess(42);
}
