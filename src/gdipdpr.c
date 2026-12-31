/*
 * ファイルから読んだ絵を大きさを指定せずに描くときの画素を、解像度の値を変えて出す (BMP の 1 m の画素の数)。
 */
#include "gdiplus.h"
#include "gdipfam.h"
IMPORT DWORD WINAPI GdipGetImageGraphicsContext(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeleteGraphics(GPOBJ g);
IMPORT DWORD WINAPI GdipDrawImageI(GPOBJ g, GPOBJ image, int x, int y);
IMPORT DWORD WINAPI GdipSetInterpolationMode(GPOBJ g, int mode);
IMPORT DWORD WINAPI GdipCreateBitmapFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipGetImageHorizontalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageVerticalResolution(GPOBJ image, DWORD *value);
IMPORT long WINAPI CreateStreamOnHGlobal(void *memory, DWORD delete_on_release, void **stream);
IMPORT void *WINAPI GlobalAlloc(unsigned flags, DWORD size);
IMPORT void *WINAPI GlobalLock(void *memory);
IMPORT BOOL WINAPI GlobalUnlock(void *memory);
static DWORD px[96 * 64];
static void p32(unsigned char *at, DWORD v) { at[0] = v; at[1] = v >> 8; at[2] = v >> 16; at[3] = v >> 24; }
static GPOBJ load(int w, int h, DWORD wppm, DWORD hppm) {
    DWORD size = 54 + (DWORD)(w * h) * 4;
    void *block = GlobalAlloc(2, size), *stream = 0;
    unsigned char *to = GlobalLock(block);
    GPOBJ image = 0;
    int i, x, y;
    for (i = 0; i < 54; i++) to[i] = 0;
    to[0] = 'B'; to[1] = 'M';
    p32(to + 2, size); p32(to + 10, 54); p32(to + 14, 40); p32(to + 18, (DWORD)w); p32(to + 22, (DWORD)h);
    to[26] = 1; to[28] = 32; p32(to + 38, wppm); p32(to + 42, hppm);
    for (y = 0; y < h; y++) for (x = 0; x < w; x++)
        p32(to + 54 + ((h - 1 - y) * w + x) * 4, 0x00010100u * (DWORD)((x * 53 + y * 97) & 255) | (DWORD)((x * 29 + y * 151) & 255));
    GlobalUnlock(block);
    CreateStreamOnHGlobal(block, 1, &stream);
    GdipCreateBitmapFromStream(stream, &image);
    return image;
}
static const unsigned short CASES[120][7] = {
    {21, 3, 3779, 3779, 6, 5, 5},
    {35, 2, 2835, 2835, 5, 4, 5},
    {28, 7, 2643, 6414, 1, 1, 0},
    {5, 2, 900, 6675, 3, 5, 0},
    {3, 9, 3778, 3778, 2, 2, 5},
    {8, 10, 4000, 4000, 4, 4, 0},
    {13, 6, 7733, 2414, 1, 4, 0},
    {22, 4, 1362, 5402, 7, 5, 0},
    {16, 3, 3782, 3782, 3, 0, 0},
    {32, 6, 3000, 3000, 7, 2, 5},
    {27, 3, 5905, 5354, 5, 1, 5},
    {24, 9, 1394, 7595, 9, 2, 5},
    {6, 5, 3779, 3779, 7, 5, 5},
    {20, 11, 1890, 3937, 9, 5, 0},
    {23, 1, 3276, 6904, 7, 2, 5},
    {27, 4, 1960, 3928, 4, 1, 5},
    {29, 7, 3780, 3780, 8, 2, 0},
    {36, 5, 2000, 2835, 6, 2, 5},
    {12, 3, 3811, 1998, 3, 5, 0},
    {28, 3, 1511, 3093, 4, 2, 0},
    {21, 3, 3779, 3779, 8, 4, 0},
    {36, 7, 2000, 2000, 6, 3, 0},
    {26, 1, 3610, 5509, 3, 0, 5},
    {11, 10, 900, 6543, 0, 0, 0},
    {40, 1, 3782, 3782, 1, 1, 0},
    {17, 6, 1890, 1890, 9, 2, 5},
    {32, 8, 4454, 2603, 7, 3, 5},
    {12, 12, 900, 7569, 4, 3, 0},
    {34, 6, 3782, 3782, 2, 5, 0},
    {34, 5, 5669, 3937, 1, 5, 0},
    {23, 4, 8282, 6018, 8, 4, 0},
    {16, 10, 2234, 5182, 3, 1, 0},
    {2, 1, 3781, 3781, 4, 3, 5},
    {39, 6, 7559, 3937, 7, 5, 5},
    {7, 4, 4666, 3574, 7, 1, 0},
    {7, 1, 1553, 8450, 7, 5, 0},
    {13, 8, 3781, 3781, 2, 3, 5},
    {26, 8, 3937, 2835, 6, 5, 5},
    {9, 1, 5712, 8506, 2, 4, 0},
    {37, 10, 7799, 3177, 7, 5, 5},
    {7, 9, 3780, 3780, 2, 3, 0},
    {14, 1, 5669, 2835, 4, 1, 0},
    {21, 5, 8733, 2973, 8, 3, 5},
    {34, 8, 7147, 8675, 9, 4, 0},
    {2, 8, 3779, 3779, 2, 4, 0},
    {10, 3, 3000, 3000, 2, 3, 0},
    {21, 11, 6450, 5852, 8, 4, 0},
    {4, 9, 1074, 4168, 0, 1, 0},
    {5, 8, 3782, 3782, 5, 4, 0},
    {13, 12, 11811, 3780, 4, 3, 0},
    {16, 12, 6483, 3559, 8, 2, 0},
    {6, 7, 900, 4488, 1, 3, 5},
    {20, 2, 3781, 3781, 2, 5, 5},
    {9, 8, 3937, 3780, 3, 5, 0},
    {11, 11, 7686, 5435, 3, 1, 0},
    {7, 6, 900, 4509, 6, 1, 0},
    {30, 8, 3781, 3781, 0, 3, 0},
    {19, 9, 4724, 4724, 1, 0, 5},
    {18, 1, 8091, 2961, 2, 2, 0},
    {33, 7, 2903, 6574, 2, 4, 0},
    {12, 7, 3779, 3779, 1, 2, 0},
    {17, 2, 3937, 3937, 9, 1, 0},
    {30, 1, 5322, 4094, 5, 4, 0},
    {5, 9, 900, 4045, 3, 0, 0},
    {20, 9, 3778, 3778, 3, 2, 0},
    {12, 5, 5669, 5669, 5, 0, 5},
    {33, 9, 5789, 3912, 3, 4, 0},
    {27, 11, 1546, 6372, 6, 5, 0},
    {15, 6, 3780, 3780, 3, 5, 0},
    {23, 1, 3937, 3937, 2, 0, 0},
    {4, 2, 7393, 4209, 6, 4, 0},
    {30, 1, 20000, 4103, 7, 1, 0},
    {22, 9, 3779, 3779, 5, 1, 0},
    {20, 4, 2835, 3937, 5, 1, 0},
    {31, 5, 3546, 3933, 8, 5, 0},
    {39, 2, 20000, 5172, 4, 0, 5},
    {20, 11, 3782, 3782, 3, 0, 0},
    {10, 11, 7559, 3780, 9, 3, 5},
    {40, 11, 8657, 8742, 2, 0, 0},
    {34, 11, 6788, 8553, 6, 5, 0},
    {28, 5, 20537, 3780, 2, 5, 0},
    {31, 12, 9500, 3780, 1, 1, 5},
    {34, 4, 15486, 4972, 1, 5, 0},
    {22, 13, 28159, 3780, 7, 1, 0},
    {10, 11, 11963, 11489, 3, 5, 0},
    {44, 7, 25958, 3780, 2, 5, 0},
    {31, 4, 25548, 3780, 1, 5, 0},
    {39, 13, 25023, 16011, 8, 5, 5},
    {31, 7, 15740, 3780, 4, 1, 0},
    {41, 10, 18855, 25902, 5, 5, 0},
    {15, 11, 21301, 7405, 3, 4, 5},
    {10, 13, 10143, 27053, 6, 3, 5},
    {45, 15, 22548, 3780, 5, 4, 0},
    {11, 14, 17745, 23205, 5, 4, 0},
    {9, 10, 19247, 3780, 8, 1, 0},
    {57, 7, 11838, 3780, 7, 4, 5},
    {13, 5, 22318, 15161, 3, 4, 0},
    {53, 9, 19356, 24371, 4, 2, 0},
    {19, 5, 15200, 3780, 1, 4, 0},
    {24, 7, 7734, 6773, 9, 3, 0},
    {16, 14, 24491, 3780, 8, 5, 5},
    {33, 9, 20514, 5392, 7, 1, 0},
    {12, 6, 22038, 3780, 6, 5, 0},
    {14, 3, 26172, 3780, 6, 5, 0},
    {12, 16, 14414, 22121, 3, 3, 0},
    {46, 8, 23136, 3780, 8, 4, 5},
    {38, 7, 10414, 3780, 6, 3, 5},
    {52, 5, 24519, 3780, 9, 3, 0},
    {52, 11, 8486, 26842, 2, 3, 0},
    {18, 8, 14900, 19451, 4, 5, 0},
    {59, 6, 20729, 3780, 4, 5, 5},
    {30, 14, 8549, 2915, 8, 3, 0},
    {52, 12, 18881, 16654, 6, 1, 0},
    {14, 6, 23003, 8445, 4, 4, 0},
    {38, 13, 18872, 3780, 2, 4, 0},
    {38, 5, 21818, 27858, 2, 4, 5},
    {33, 14, 10382, 3780, 3, 2, 0},
    {17, 12, 22848, 3780, 8, 3, 0},
    {43, 11, 11892, 3780, 2, 5, 0},
    {35, 16, 13983, 3780, 1, 3, 0},
};
void entry(void) {
    DWORD token; int k, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    SetLastError(MARK);
    for (k = 0; k < 120; k++) {
        const unsigned short *c = CASES[k];
        GPOBJ image = load(c[0], c[1], c[2], c[3]), canvas = 0, g = 0;
        DWORD st;
        for (i = 0; i < 96 * 64; i++) px[i] = 0;
        GdipCreateBitmapFromScan0(96, 64, 384, 0x26200a, (PIXEL_BYTE *)px, &canvas);
        GdipGetImageGraphicsContext(canvas, &g);
        if (c[6]) GdipSetInterpolationMode(g, c[6]);
        st = GdipDrawImageI(g, image, c[4], c[5]);
        GdipDeleteGraphics(g);
        GdipDisposeImage(canvas);
        GdipDisposeImage(image);
        say("r "); say_hex((DWORD)k); say(" "); say_status(st); end_line();
        for (i = 0; i < 96 * 64; i++) if (px[i]) { say("p "); say_hex((DWORD)i); say(" "); say_hex(px[i]); end_line(); }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
