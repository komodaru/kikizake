#define OUT_HELD 32768
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipSetSmoothingMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int unit);
IMPORT DWORD WINAPI GdipSetPageScale(GPOBJ g, REAL scale);
IMPORT DWORD WINAPI GdipScaleWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipTranslateWorldTransform(GPOBJ g, REAL x, REAL y, int order);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
static DWORD pixels[1024];
static GPOBJ g, image;
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD c, GPOBJ *b);
IMPORT DWORD WINAPI GdipFillPolygon(GPOBJ g, GPOBJ b, const void *p, int n, int mode);
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ b);
static void dump(DWORD id, DWORD st) {
    int i;
    say("d "); say_hex(id); say(" "); say_hex(st);
    for (i = 0; i < 1024; i++) if (pixels[i] >> 24) { say(" "); say_hex((DWORD)i << 16 | pixels[i] >> 24); }
    end_line(); gp_flush();
    for (i = 0; i < 1024; i++) pixels[i] = 0;
}
__attribute__((unused)) static void row(DWORD id, DWORD st) {
    DWORD sum = 2166136261u;
    int i, x, y;
    say("r "); say_hex(id); say(" "); say_hex(st);
    for (i = 0; i < 1024; i++) sum = (sum ^ pixels[i]) * 16777619u;
    say(" "); say_hex(sum);
    for (y = 0; y < 32; y++) { DWORD bits = 0; for (x = 0; x < 32; x++) if (pixels[y * 32 + x] >> 24) bits |= 1u << x; say(" "); say_hex(bits); }
    end_line();
    for (i = 0; i < 1024; i++) pixels[i] = 0;
}
IMPORT DWORD WINAPI GdipFillRectangles(GPOBJ g, GPOBJ b, const DWORD *r, int n);
IMPORT DWORD WINAPI GdipDrawEllipse(GPOBJ g, GPOBJ p, DWORD x, DWORD y, DWORD w, DWORD h);
IMPORT DWORD WINAPI GdipDrawBezier(GPOBJ g, GPOBJ p, DWORD a, DWORD b, DWORD c, DWORD d, DWORD e, DWORD f, DWORD g2, DWORD h);
IMPORT DWORD WINAPI GdipDrawPath(GPOBJ g, GPOBJ p, GPOBJ path);
IMPORT DWORD WINAPI GdipCreatePath(int fill, GPOBJ *path);
IMPORT DWORD WINAPI GdipCreatePath2(const DWORD *pts, const PIXEL_BYTE *types, int count, int fill, GPOBJ *path);
IMPORT DWORD WINAPI GdipDeletePath(GPOBJ path);
void entry(void) {
    DWORD token = gp_start();
    GPOBJ pen = 0, path = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateBitmapFromScan0(32, 32, 128, 0x26200a, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &g);
    GdipCreatePen1(0xffffffff, 0x3f800000, 0, &pen);
    GdipSetSmoothingMode(g, 4);
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41b00000,0x41cd999a}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x0, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41b00000,0x41cd999a,0x41b00000,0x41cd999a}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x1, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x4129999a,0x41cd999a}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x10, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x4129999a,0x41cd999a,0x4129999a,0x41cd999a}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x11, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41b00000,0x40d00000}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x20, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41b00000,0x40d00000,0x41b00000,0x40d00000}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x21, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x4129999a,0x40d00000}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x30, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x4129999a,0x40d00000,0x4129999a,0x40d00000}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x31, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41cf3333,0x41ae6666}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x40, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41cf3333,0x41ae6666,0x41cf3333,0x41ae6666}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x41, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x40d66666,0x41ae6666}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x50, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x40d66666,0x41ae6666,0x40d66666,0x41ae6666}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x51, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41cf3333,0x41266666}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x60, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41cf3333,0x41266666,0x41cf3333,0x41266666}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x61, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x40d66666,0x41266666}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x70, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x40d66666,0x41266666,0x40d66666,0x41266666}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x71, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41826666,0x41cb3333}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x80, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41826666,0x41cb3333,0x41826666,0x41cb3333}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x81, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41826666,0x40d9999a}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0x90, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41826666,0x40d9999a,0x41826666,0x40d9999a}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0x91, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41cccccd,0x4180cccd}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0xa0, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x41cccccd,0x4180cccd,0x41cccccd,0x4180cccd}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0xa1, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x40e00000,0x4180cccd}; static const PIXEL_BYTE T[] = {0,1};
      GdipCreatePath2(P, T, 2, 0, &path); dump(0xb0, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    { static const DWORD P[] = {0x41826666,0x4180cccd,0x40e00000,0x4180cccd,0x40e00000,0x4180cccd}; static const PIXEL_BYTE T[] = {0,1,1};
      GdipCreatePath2(P, T, 3, 0, &path); dump(0xb1, GdipDrawPath(g, pen, path)); GdipDeletePath(path); path = 0; }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
