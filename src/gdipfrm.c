/* 動く GIF のコマ、AddPathRectangles、CreateBitmapFromGdiDib。 */
#include "gdiplus.h"
#include "gdipbmp.h"
int _fltused;
IMPORT long WINAPI CreateStreamOnHGlobal(void *memory, DWORD delete_on_release, void **stream);
IMPORT void *WINAPI GlobalAlloc(unsigned flags, DWORD size);
IMPORT void *WINAPI GlobalLock(void *memory);
IMPORT BOOL WINAPI GlobalUnlock(void *memory);
IMPORT DWORD WINAPI GdipLoadImageFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipImageGetFrameDimensionsCount(GPOBJ image, DWORD *count);
IMPORT DWORD WINAPI GdipImageGetFrameDimensionsList(GPOBJ image, void *ids, DWORD count);
IMPORT DWORD WINAPI GdipImageGetFrameCount(GPOBJ image, const void *dimension, DWORD *count);
IMPORT DWORD WINAPI GdipImageSelectActiveFrame(GPOBJ image, const void *dimension, DWORD index);
IMPORT DWORD WINAPI GdipGetPropertyCount(GPOBJ image, DWORD *count);
IMPORT DWORD WINAPI GdipGetPropertyIdList(GPOBJ image, DWORD count, DWORD *list);
IMPORT DWORD WINAPI GdipGetPropertyItemSize(GPOBJ image, DWORD id, DWORD *size);
IMPORT DWORD WINAPI GdipGetPropertyItem(GPOBJ image, DWORD id, DWORD size, void *buffer);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipCreatePath(int fill, GPOBJ *path);
IMPORT DWORD WINAPI GdipDeletePath(GPOBJ path);
IMPORT DWORD WINAPI GdipAddPathRectangles(GPOBJ path, const float *rects, int count);
IMPORT DWORD WINAPI GdipAddPathRectanglesI(GPOBJ path, const int *rects, int count);
IMPORT DWORD WINAPI GdipGetPointCount(GPOBJ path, int *count);
IMPORT DWORD WINAPI GdipGetPathPoints(GPOBJ path, float *points, int count);
IMPORT DWORD WINAPI GdipGetPathTypes(GPOBJ path, unsigned char *types, int count);
IMPORT DWORD WINAPI GdipCreateBitmapFromGdiDib(const void *info, void *data, GPOBJ *image);
static const unsigned char GIF[] = {71,73,70,56,57,97,4,0,2,0,145,3,0,255,0,0,0,255,0,0,0,255,255,255,255,33,255,11,78,69,84,83,67,65,80,69,50,46,48,3,1,5,0,0,33,249,4,4,10,0,0,0,44,0,0,0,0,4,0,2,0,0,2,5,4,8,48,97,82,0,33,249,4,9,20,0,3,0,44,1,0,0,0,2,0,2,0,0,2,3,212,56,21,0,33,249,4,13,0,0,3,0,44,2,0,0,0,2,0,1,0,0,2,2,204,10,0,33,249,4,1,7,0,3,0,44,0,0,1,0,2,0,1,0,0,2,2,212,10,0,59};

static const DWORD TIME[4] = {0x6aedbd6d, 0x418a3fb5, 0x457fa683, 0x72c89d22};
static const DWORD PAGE[4] = {0x7462dc86, 0x4c7e6180, 0x73ee3f8e, 0x83a4a733};

static void pixels(GPOBJ image, int w, int h) {
    DWORD c; int x, y;
    for (y = 0; y < h; y++) for (x = 0; x < w; x++) { c = 0x1234; GdipBitmapGetPixel(image, x, y, &c); say(" "); say_hex(c); }
}

static void state(GPOBJ image) {
    DWORD f = 0, g = 0;
    GdipGetImagePixelFormat(image, &f); GdipGetImageFlags(image, &g); say(" "); say_hex(f); say(" "); say_hex(g); pixels(image, 4, 2); end_line(); gp_flush();
}

static void frames(const char *name, GPOBJ image) {
    DWORD n = 77, count = 77, ids[8] = {0}, list[32] = {0}, i, j, size; static unsigned char buffer[600];
    say(name); say(" dims "); say_status(GdipImageGetFrameDimensionsCount(image, &n)); say(" "); say_dec(n);
    say_status(GdipImageGetFrameDimensionsList(image, ids, n)); say_words(ids, 4);
    say(" time "); say_status(GdipImageGetFrameCount(image, TIME, &count)); say(" "); say_dec(count);
    count = 77; say(" page "); say_status(GdipImageGetFrameCount(image, PAGE, &count)); say(" "); say_dec(count); end_line();
    n = 77; say("props "); say_status(GdipGetPropertyCount(image, &n)); say(" "); say_dec(n);
    say_status(GdipGetPropertyIdList(image, n, list)); say_words(list, n < 32 ? n : 0); end_line(); gp_flush();
    for (i = 0; i < n && i < 32; i++) {
        size = 0; say("p "); say_hex(list[i]); say(" "); say_status(GdipGetPropertyItemSize(image, list[i], &size)); say(" "); say_dec(size);
        if (size <= sizeof buffer) {
            DWORD *head = (DWORD *)buffer;
            say(" "); say_status(GdipGetPropertyItem(image, list[i], size, buffer)); say(" "); say_hex(head[0]); say(" "); say_dec(head[1]); say(" "); say_dec(head[2] & 0xffff); say(" v");
            for (j = 0; j < head[1] && j < 40; j++) { say(" "); say_dec(buffer[16 + j]); }
        }
        end_line(); gp_flush();
    }
}

static void path(const char *name, DWORD status, GPOBJ p) {
    int n = -1, i; float pts[60]; unsigned char types[30];
    say(name); say(" "); say_status(status); GdipGetPointCount(p, &n); say(" "); say_dec(n);
    if (n > 0 && n <= 30) {
        GdipGetPathPoints(p, pts, n); GdipGetPathTypes(p, types, n); say_words((const DWORD *)pts, n * 2);
        for (i = 0; i < n; i++) { say(" "); say_dec(types[i]); }
    }
    end_line(); gp_flush();
}

static void dib(const char *name, int width, int height, int bpp, DWORD compression, const DWORD *colors, int used) {
    static DWORD info[10 + 256]; static unsigned char data[64]; GPOBJ image = 0; int i; DWORD s, f = 0, g = 0;
    for (i = 0; i < 10 + 256; i++) info[i] = 0;
    info[0] = 40; info[1] = width; info[2] = height; info[3] = 1 | (bpp << 16); info[4] = compression; info[8] = used;
    for (i = 0; i < used; i++) info[10 + i] = colors[i];
    for (i = 0; i < 64; i++) data[i] = (unsigned char)(i * 7 + 3);
    SetLastError(MARK);
    s = GdipCreateBitmapFromGdiDib(info, data, &image); say(name); say(" "); say_status(s);
    if (!s) {
        GdipGetImagePixelFormat(image, &f); GdipGetImageFlags(image, &g); say(" "); say_hex(f); say(" "); say_hex(g);
        pixels(image, width < 4 ? width : 4, (height < 0 ? -height : height) < 2 ? 1 : 2);
        data[0] ^= 0xff; data[1] ^= 0xff; say(" after"); pixels(image, 2, 1);
        GdipDisposeImage(image);
    }
    end_line(); gp_flush();
}

void entry(void) {
    DWORD token = gp_start(), i, count;
    GPOBJ image = 0, plain = 0, p = 0; void *block, *stream = 0; unsigned char *to;
    static const float R[8] = {1, 2, 10, 5, 20, 3, 4, 6};
    static const float NEG[4] = {5, 5, -2, 3};
    static const float ZERO[4] = {5, 5, 0, 3};
    static const int RI[8] = {1, 2, 10, 5, 20, 3, 4, 6};
    static const DWORD COLORS[4] = {0x000000ff, 0x0000ff00, 0x00ff0000, 0x00808080};
    out = GetStdHandle(STD_OUTPUT_HANDLE);

    block = GlobalAlloc(2, sizeof GIF); to = GlobalLock(block); for (i = 0; i < sizeof GIF; i++) to[i] = GIF[i]; GlobalUnlock(block);
    CreateStreamOnHGlobal(block, 1, &stream);
    say("load "); say_status(GdipLoadImageFromStream(stream, &image)); end_line();
    frames("gif", image);
    say("f0"); state(image);
    for (i = 1; i < 4; i++) { say("select "); say_status(GdipImageSelectActiveFrame(image, TIME, i)); state(image); }
    say("back "); say_status(GdipImageSelectActiveFrame(image, TIME, 1)); state(image);
    say("zero "); say_status(GdipImageSelectActiveFrame(image, TIME, 0)); state(image);
    say("skip "); say_status(GdipImageSelectActiveFrame(image, TIME, 3)); state(image);
    SetLastError(MARK); say("bad "); say_status(GdipImageSelectActiveFrame(image, TIME, 4)); say(" "); say_status(GdipImageSelectActiveFrame(image, PAGE, 0)); say(" "); say_status(GdipImageSelectActiveFrame(image, PAGE, 1)); state(image);
    { GPOBJ copy = 0; GdipImageSelectActiveFrame(image, TIME, 2); say("clone "); say_status(GdipCloneImage(image, &copy)); count = 0; GdipImageGetFrameCount(copy, TIME, &count); say(" "); say_dec(count); state(copy); say("cframe1 "); say_status(GdipImageSelectActiveFrame(copy, TIME, 1)); state(copy); GdipDisposeImage(copy); }
    GdipCreateBitmapFromScan0(4, 2, 0, ARGB, 0, &plain);
    frames("memory", plain);
    SetLastError(MARK); say("memory select "); say_status(GdipImageSelectActiveFrame(plain, PAGE, 0)); say(" "); say_status(GdipImageSelectActiveFrame(plain, PAGE, 1)); say(" "); say_status(GdipImageSelectActiveFrame(plain, TIME, 0)); end_line();
    SetLastError(MARK); say("null "); say_status(GdipImageGetFrameCount(0, PAGE, &count)); say(" "); say_status(GdipImageGetFrameCount(image, 0, &count)); say(" "); say_status(GdipImageGetFrameCount(image, PAGE, 0)); say(" "); say_status(GdipImageSelectActiveFrame(0, PAGE, 0)); say(" "); say_status(GdipImageSelectActiveFrame(image, 0, 0)); say(" "); say_status(GdipGetPropertyItemSize(image, 0x999, &count)); say(" "); say_status(GdipGetPropertyItem(image, 0x5100, 1, &count)); end_line(); gp_flush();

    GdipCreatePath(0, &p); path("rects", GdipAddPathRectangles(p, R, 2), p); path("again", GdipAddPathRectanglesI(p, RI, 1), p); GdipDeletePath(p);
    GdipCreatePath(0, &p); path("neg", GdipAddPathRectangles(p, NEG, 1), p); path("zerow", GdipAddPathRectangles(p, ZERO, 1), p); path("count0", GdipAddPathRectangles(p, R, 0), p);
    SetLastError(MARK); path("countneg", GdipAddPathRectangles(p, R, -1), p); path("nullr", GdipAddPathRectangles(p, 0, 1), p); say("nullp "); say_status(GdipAddPathRectangles(0, R, 1)); end_line(); gp_flush();

    dib("d24", 3, 2, 24, 0, 0, 0); dib("d24top", 3, -2, 24, 0, 0, 0); dib("d32", 2, 2, 32, 0, 0, 0); dib("d8", 4, 2, 8, 0, COLORS, 4); dib("d4", 4, 2, 4, 0, COLORS, 4); dib("d1", 4, 2, 1, 0, COLORS, 2);
    dib("d16", 4, 2, 16, 0, 0, 0); dib("bits16", 4, 2, 16, 3, COLORS, 3); dib("rle", 4, 2, 8, 1, COLORS, 4); dib("wide0", 0, 2, 24, 0, 0, 0);
    say("dnull "); say_status(GdipCreateBitmapFromGdiDib(0, (void *)COLORS, &plain)); say(" "); say_status(GdipCreateBitmapFromGdiDib(COLORS, 0, &plain)); say(" "); say_status(GdipCreateBitmapFromGdiDib(COLORS, (void *)COLORS, 0)); end_line();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
