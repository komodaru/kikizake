/*
 * GDI+ の絵の画素を貸し出す GdipBitmapLockBits と、返す GdipBitmapUnlockBits の格子。
 *
 * 色の並び・印・長方形・呼び元の置き場所の組み合わせと、貸し出している間の他の関数の答えを書く。確保したメモリの番地は書かず、
 * 絵の画素をそのまま指しているかだけを書く。
 */
#include "gdiplus.h"
#include "gdipbmp.h"

IMPORT DWORD WINAPI GdipCloneImage(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *width);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *flags);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImagePaletteSize(GPOBJ image, int *size);

#define STRIDE 128
#define ROWS 4
static PIXEL_BYTE given[STRIDE * ROWS];
static PIXEL_BYTE mine[STRIDE * ROWS + 64];

static void fill(PIXEL_BYTE *bytes, DWORD count) {
    DWORD i;
    for (i = 0; i < count; i++) {
        bytes[i] = (PIXEL_BYTE)next_random();
    }
}

/* 呼び元の画素を使う 12 × 4 の絵。 */
static GPOBJ lend(DWORD format) {
    GPOBJ image = NULL;
    fill(given, sizeof given);
    GdipCreateBitmapFromScan0(12, ROWS, STRIDE, format, given, &image);
    return image;
}

static void say_data(const BITMAPDATA *data) {
    say_words((const DWORD *)data, 4);
    if (data->scan0 >= given && data->scan0 < given + sizeof given) {
        say(" bitmap+");
        say_hex((DWORD)(data->scan0 - given));
    } else if (data->scan0 >= mine && data->scan0 < mine + sizeof mine) {
        say(" mine+");
        say_hex((DWORD)(data->scan0 - mine));
    } else {
        say(data->scan0 == NULL ? " null" : " other");
    }
}

static void locks(void) {
    static const DWORD ODD[8] = {0, 1, 0x0026200b, 0x0000200a, 0x0000200f, 0x00102004, 0x00020003, 0xffffffff};
    static const DWORD FLAGS[11] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 0x10001, 0xffffffff};
    DWORD i, j, k;
    for (i = 0; i < FORMATS; i++) {
        GPOBJ image = lend(FORMAT[i]);
        for (j = 0; j < FORMATS + 8; j++) {
            for (k = 0; k < 11; k++) {
                static const int RECT[4] = {2, 1, 5, 2};
                BITMAPDATA data = {99, 98, 96, 97, mine + 8, 95};
                DWORD format = j < FORMATS ? FORMAT[j] : ODD[j - FORMATS];
                DWORD status;
                if (k > 3 && j > 1 && i > 3 && i != 9) {
                    continue;
                }
                status = GdipBitmapLockBits(image, RECT, FLAGS[k], format, &data);
                say("lock ");
                say_hex(FORMAT[i]);
                say(" ");
                say_hex(format);
                say(" ");
                say_hex(FLAGS[k]);
                say("=");
                say_status(status);
                say_data(&data);
                say_words(&data.reserved, 1);
                status = GdipBitmapUnlockBits(image, &data);
                say(" ");
                say_status(status);
                say_data(&data);
                end_line();
            }
        }
        GdipDisposeImage(image);
    }
}

static void rects(void) {
    static const int RECTS[24][4] = {
        {0, 0, 12, 4}, {0, 0, 0, 4}, {0, 0, 12, 0}, {0, 0, -1, 4}, {0, 0, 12, -1}, {-1, 0, 5, 4}, {0, -1, 5, 4}, {1, 0, 12, 4},
        {0, 1, 12, 4}, {11, 3, 1, 1}, {12, 0, 1, 1}, {0, 4, 1, 1}, {1, 0, 2147483647, 1}, {2147483647, 0, 2147483647, 1}, {0, 0, 13, 1}, {0, 0, 1, 5},
        {1, 0, 3, 1}, {2, 0, 3, 1}, {3, 0, 3, 1}, {4, 0, 3, 1}, {8, 1, 4, 3}, {7, 1, 5, 3}, {-2147483647 - 1, 0, 1, 1}, {12, 4, 0, 0},
    };
    static const DWORD OWN[5] = {0, 1, 2, 7, 9};
    DWORD i, j, k;
    for (i = 0; i < 5; i++) {
        DWORD format = FORMAT[OWN[i]];
        GPOBJ image = lend(format);
        for (j = 0; j < 24; j++) {
            for (k = 1; k < 4; k++) {
                BITMAPDATA data = {99, 98, 96, 97, NULL, 95};
                DWORD status = GdipBitmapLockBits(image, RECTS[j], k, format, &data);
                say("rect ");
                say_hex(format);
                say(" ");
                say_hex(k);
                say_words((const DWORD *)RECTS[j], 4);
                say("=");
                say_status(status);
                say_data(&data);
                if (status == 0 && data.stride != 0) {
                    DWORD y;
                    if (k != 2) {
                        for (y = 0; y < (DWORD)data.height; y++) {
                            say(" ");
                            say_bytes(data.scan0 + (int)y * data.stride, ((DWORD)data.width * (format >> 8 & 255u) + 7u) / 8u);
                        }
                    }
                    if (k != 1) {
                        for (y = 0; y < (DWORD)data.height; y++) {
                            fill(data.scan0 + (int)y * data.stride, ((DWORD)data.width * (format >> 8 & 255u) + 7u) / 8u);
                        }
                    }
                }
                say(" ");
                say_status(GdipBitmapUnlockBits(image, &data));
                end_line();
                if (k != 1 && status == 0) {
                    DWORD y;
                    say("after");
                    for (y = 0; y < ROWS; y++) {
                        say(" ");
                        say_bytes(given + y * STRIDE, (12u * (format >> 8 & 255u) + 7u) / 8u);
                    }
                    end_line();
                }
            }
        }
        GdipDisposeImage(image);
    }
}

/* 呼び元の置き場所 (ImageLockModeUserInputBuf)。 */
static void buffers(void) {
    static const int STRIDES[9] = {64, 20, 19, 21, 0, -64, -20, 4, 1};
    static const DWORD FROM[4] = {9, 7, 2, 1};
    DWORD i, j, k, m;
    for (i = 0; i < 4; i++) {
        for (j = 0; j < 9; j++) {
            for (k = 5; k < 8; k++) {
                for (m = 0; m < 2; m++) {
                    static const int RECT[4] = {2, 1, 5, 2};
                    GPOBJ image = lend(FORMAT[FROM[i]]);
                    BITMAPDATA data = {5, 2, 0, 0, mine + 128, 95};
                    DWORD status, format = m == 0 ? ARGB : FORMAT[FROM[i]];
                    data.stride = STRIDES[j];
                    data.format = format;
                    fill(mine, sizeof mine);
                    status = GdipBitmapLockBits(image, RECT, k, format, &data);
                    say("buffer ");
                    say_hex(FORMAT[FROM[i]]);
                    say(" ");
                    say_hex((DWORD)STRIDES[j]);
                    say(" ");
                    say_hex(k);
                    say(" ");
                    say_hex(format);
                    say("=");
                    say_status(status);
                    say_data(&data);
                    say(" ");
                    say_bytes(mine + 56, 144);
                    say(" ");
                    say_status(GdipBitmapUnlockBits(image, &data));
                    say(" ");
                    say_bytes(given + STRIDE, 48);
                    say(" ");
                    say_bytes(given + 2 * STRIDE, 48);
                    end_line();
                    GdipDisposeImage(image);
                }
            }
        }
    }
}

/* 貸し出している間の他の関数。 */
static void busy(DWORD format, DWORD flags, DWORD asked) {
    GPOBJ image = lend(format), copy = (GPOBJ)UNSET;
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0}, other = {1, 2, 3, 4, NULL, 5};
    DWORD word = UNSET;
    int size = -1;
    static DWORD palette[260];
    say("busy ");
    say_hex(format);
    say(" ");
    say_hex(flags);
    say(" ");
    say_hex(asked);
    end_line();
    refused("unlock.first", GdipBitmapUnlockBits(image, &data));
    refused("lock", GdipBitmapLockBits(image, NULL, flags, asked, &data));
    say_data(&data);
    end_line();
    refused("lock.again", GdipBitmapLockBits(image, NULL, flags, asked, &other));
    say_data(&other);
    end_line();
    refused("get", GdipBitmapGetPixel(image, 0, 0, &word));
    refused("set", GdipBitmapSetPixel(image, 1, 1, 0xff123456));
    refused("get.outside", GdipBitmapGetPixel(image, -1, 0, &word));
    refused("width", GdipGetImageWidth(image, &word));
    refused("flags", GdipGetImageFlags(image, &word));
    refused("format", GdipGetImagePixelFormat(image, &word));
    say_words(&word, 1);
    end_line();
    refused("size", GdipGetImagePaletteSize(image, &size));
    refused("palette", GdipGetImagePalette(image, palette, size));
    refused("palette.set", GdipSetImagePalette(image, palette));
    refused("clone", GdipCloneImage(image, &copy));
    if (copy != NULL && copy != (GPOBJ)UNSET) {
        refused("clone.unlock", GdipBitmapUnlockBits(copy, &other));
        refused("clone.dispose", GdipDisposeImage(copy));
    }
    refused("unlock.null", GdipBitmapUnlockBits(image, NULL));
    refused("unlock", GdipBitmapUnlockBits(image, &data));
    refused("unlock.again", GdipBitmapUnlockBits(image, &data));
    GdipBitmapLockBits(image, NULL, flags, asked, &data);
    refused("dispose", GdipDisposeImage(image));
}

/* 返すときに渡す記述を書き換える。 */
static void altered(void) {
    DWORD i;
    for (i = 0; i < 9; i++) {
        static const int RECT[4] = {1, 1, 4, 2};
        GPOBJ image = new_bitmap(8, 4, ARGB);
        BITMAPDATA data = {0, 0, 0, 0, NULL, 0}, kept, whole = {0, 0, 0, 0, NULL, 0};
        PIXEL_BYTE *at;
        DWORD y;
        GdipBitmapLockBits(image, RECT, 3, FORMAT[7], &data);
        kept = data;
        for (y = 0; y < 24; y++) {
            data.scan0[y] = (PIXEL_BYTE)(16 + y);
        }
        at = data.scan0;
        fill(mine, sizeof mine);
        if (i == 1) data.width = 2;
        if (i == 2) data.height = 1;
        if (i == 3) data.stride = 4;
        if (i == 4) data.format = ARGB;
        if (i == 5) data.reserved = data.reserved & 0xffff0000u;
        if (i == 6) data.reserved = 0;
        if (i == 7) data.width = 5;
        if (i == 8) { data.width = 0; data.height = 0; data.stride = 0; data.format = 0; data.scan0 = NULL; data.reserved = 0; }
        say("altered ");
        say_hex(i);
        refused("", GdipBitmapUnlockBits(image, &data));
        say(at == data.scan0 ? "same" : "changed");
        say_words((const DWORD *)&data, 4);
        end_line();
        GdipBitmapUnlockBits(image, &kept);
        GdipBitmapLockBits(image, NULL, 1, ARGB, &whole);
        for (y = 0; y < 4; y++) {
            say(" ");
            say_bytes(whole.scan0 + y * 32, 32);
        }
        end_line();
        GdipBitmapUnlockBits(image, &whole);
        GdipDisposeImage(image);
    }
}

static void refusals(void) {
    GPOBJ image = lend(ARGB);
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0};
    refused("lock.null", GdipBitmapLockBits(NULL, NULL, 1, ARGB, &data));
    refused("lock.null_out", GdipBitmapLockBits(image, NULL, 1, ARGB, NULL));
    refused("unlock.null", GdipBitmapUnlockBits(NULL, &data));
    refused("unlock.null_data", GdipBitmapUnlockBits(image, NULL));
    refused("lock.after", GdipBitmapLockBits(image, NULL, 1, ARGB, &data));
    GdipBitmapUnlockBits(image, &data);
    GdipDisposeImage(image);
}

void entry(void) {
    DWORD token, i;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    say("gdiplock: start\r\n");
    token = gp_start();
    locks();
    rects();
    buffers();
    for (i = 1; i < 4; i++) {
        busy(ARGB, i, ARGB);
        busy(ARGB, i, FORMAT[7]);
        busy(FORMAT[2], i, FORMAT[2]);
        busy(FORMAT[3], i, FORMAT[3]);
        busy(FORMAT[3], i, ARGB);
    }
    altered();
    refusals();
    GdiplusShutdown(token);
    say("gdiplock: end\r\n");
    gp_flush();
    ExitProcess(42);
}
