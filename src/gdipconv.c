/*
 * GDI+ の絵の色の並びの変換。14 個の並びの全ての組を、読む向き (GdipBitmapLockBits) と書く向き (GdipBitmapUnlockBits) で測る。
 *
 * 初めの画素はそのまま書き、多い画素は FNV-1a の和で書く。パレットの並びへは 5 ビットずつの全ての色を、かけ算済みの並びとは
 * 色と不透明度の全ての組を通す。
 */
#include "gdiplus.h"
typedef unsigned short WORD;
#include "gdipbmp.h"

#define WIDE 256
#define TALL 256

static PIXEL_BYTE pixels[WIDE * TALL * 8];

/* 行ごとに 32 ビットずつ混ぜた和。どの並びでも 256 画素の行は 32 ビットの倍数。 */
static DWORD digest(const BITMAPDATA *data, DWORD bits) {
    DWORD hash = 0x811c9dc5u, y, x, count = (DWORD)data->width * bits / 32u;
    for (y = 0; y < (DWORD)data->height; y++) {
        const DWORD *row = (const DWORD *)(data->scan0 + (int)y * data->stride);
        for (x = 0; x < count; x++) {
            hash = (hash ^ row[x]) * 0x01000193u;
        }
    }
    return hash;
}

/* `rows` 行の画素 (かけ算済みでも値の範囲を絞らない)。 */
static void scatter(DWORD bits, DWORD rows) {
    DWORD i, count = WIDE * bits / 16u * rows;
    for (i = 0; i < count; i++) {
        ((WORD *)pixels)[i] = (WORD)next_random();
    }
}

static DWORD bits_of(DWORD format) {
    return format >> 8 & 255u;
}

static GPOBJ over_pixels(DWORD format, DWORD rows) {
    GPOBJ image = NULL;
    GdipCreateBitmapFromScan0(WIDE, (int)rows, (int)(WIDE * bits_of(format) / 8u), format, pixels, &image);
    return image;
}

/* 並び `format` の画素を `asked` で読む。 */
static void read_as(const char *name, DWORD format, DWORD asked, DWORD rows, DWORD shown) {
    GPOBJ image = over_pixels(format, rows);
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0};
    DWORD status = GdipBitmapLockBits(image, NULL, 1, asked, &data);
    say(name);
    say(" ");
    say_hex(format);
    say(" ");
    say_hex(asked);
    say("=");
    say_status(status);
    if (status == 0) {
        say(" ");
        say_hex(digest(&data, bits_of(asked)));
        say(" ");
        say_bytes(data.scan0, (shown * bits_of(asked) + 7u) / 8u);
        GdipBitmapUnlockBits(image, &data);
    }
    end_line();
    GdipDisposeImage(image);
}

static PIXEL_BYTE target[WIDE * 8 * 2];

/* 並び `asked` の画素を、並び `format` の絵に書く。 */
static void write_as(DWORD format, DWORD asked) {
    GPOBJ image = NULL;
    BITMAPDATA data = {WIDE, 2, 0, 0, pixels, 0};
    DWORD status, i;
    for (i = 0; i < sizeof target; i++) {
        target[i] = (PIXEL_BYTE)i;
    }
    GdipCreateBitmapFromScan0(WIDE, 2, (int)(WIDE * bits_of(format) / 8u), format, target, &image);
    data.stride = (int)(WIDE * bits_of(asked) / 8u);
    data.format = asked;
    status = GdipBitmapLockBits(image, NULL, 6, asked, &data);
    say("write ");
    say_hex(format);
    say(" ");
    say_hex(asked);
    say("=");
    say_status(status);
    if (status == 0) {
        BITMAPDATA whole = {WIDE, 2, 0, 0, target, 0};
        whole.stride = (int)(WIDE * bits_of(format) / 8u);
        say(" ");
        say_status(GdipBitmapUnlockBits(image, &data));
        say(" ");
        say_hex(digest(&whole, bits_of(format)));
        say(" ");
        say_bytes(target, bits_of(format));
    }
    end_line();
    GdipDisposeImage(image);
}

static void every_pair(void) {
    DWORD i, j;
    for (i = 0; i < FORMATS; i++) {
        for (j = 0; j < FORMATS; j++) {
            scatter(bits_of(FORMAT[i]), 2);
            read_as("read", FORMAT[i], FORMAT[j], 2, 8);
            scatter(bits_of(FORMAT[j]), 2);
            write_as(FORMAT[i], FORMAT[j]);
        }
    }
}

/* 5 ビットずつの全ての色を、パレットの並びの絵に書く。 */
static void every_color(void) {
    DWORD i, k;
    for (k = 0; k < 32768; k++) {
        ((WORD *)pixels)[k] = (WORD)k;
    }
    for (i = 0; i < 3; i++) {
        GPOBJ image = new_bitmap(WIDE, 128, FORMAT[i]);
        BITMAPDATA data = {WIDE, 128, WIDE * 2, 0x00021005, pixels, 0}, whole = {0, 0, 0, 0, NULL, 0};
        say("color ");
        say_hex(FORMAT[i]);
        say("=");
        say_status(GdipBitmapLockBits(image, NULL, 6, 0x00021005, &data));
        say_status(GdipBitmapUnlockBits(image, &data));
        GdipBitmapLockBits(image, NULL, 1, FORMAT[i], &whole);
        say(" ");
        say_hex(digest(&whole, bits_of(FORMAT[i])));
        GdipBitmapUnlockBits(image, &whole);
        end_line();
        GdipDisposeImage(image);
    }
}

/* 色と不透明度の全ての組。 */
static void every_alpha(void) {
    DWORD x, y, i;
    for (y = 0; y < 256; y++) {
        for (x = 0; x < 256; x++) {
            PIXEL_BYTE *at = pixels + (y * 256 + x) * 4;
            at[0] = (PIXEL_BYTE)x;
            at[1] = (PIXEL_BYTE)(255 - x);
            at[2] = (PIXEL_BYTE)(x * 7);
            at[3] = (PIXEL_BYTE)y;
        }
    }
    read_as("alpha", ARGB, PARGB, 256, 0);
    read_as("alpha", PARGB, ARGB, 256, 0);
    for (i = 0; i < FORMATS; i++) {
        read_as("alpha", ARGB, FORMAT[i], 256, 4);
        read_as("alpha", PARGB, FORMAT[i], 256, 4);
    }
}

/* 16 ビットの色の全ての値。 */
static void every_word(void) {
    DWORD i;
    WORD *words = (WORD *)pixels;
    for (i = 0; i < 65536; i++) {
        words[i * 4] = (WORD)i;
        words[i * 4 + 1] = (WORD)(i * 3);
        words[i * 4 + 2] = (WORD)(65535 - i);
        words[i * 4 + 3] = (WORD)(i % 8200u);
    }
    read_as("word", 0x0034400d, ARGB, 256, 4);
    read_as("word", 0x001c400e, ARGB, 256, 4);
    read_as("word", 0x0034400d, 0x001c400e, 256, 4);
    read_as("word", 0x001c400e, 0x0034400d, 256, 4);
    read_as("word", 0x001c400e, PARGB, 256, 4);
    read_as("word", 0x0034400d, 0x0010300c, 256, 4);
}

/* 替えたパレットの絵へ、いろいろな色を書く。 */
static void own_palettes(void) {
    static DWORD palette[258];
    DWORD i, j, k;
    for (i = 0; i < 3; i++) {
        for (j = 0; j < 6; j++) {
            GPOBJ image = new_bitmap(WIDE, 128, FORMAT[i]);
            BITMAPDATA data = {WIDE, 128, WIDE * 2, 0x00021005, pixels, 0}, whole = {0, 0, 0, 0, NULL, 0};
            palette[0] = 0;
            palette[1] = 1u << bits_of(FORMAT[i]);
            /* 並びの表せる番号より多い色 */
            if (j == 1) {
                palette[1] = 256;
            }
            for (k = 0; k < palette[1]; k++) {
                DWORD color = (next_random() << 16) | next_random();
                palette[2 + k] = j < 3 ? color | 0xff000000u : (j < 5 ? color : color & 0x00ffffffu);
            }
            if (j == 2) {
                palette[1] = palette[1] / 2 + 1;
            }
            for (k = 0; k < 32768; k++) {
                ((WORD *)pixels)[k] = (WORD)k;
            }
            say("own ");
            say_hex(FORMAT[i]);
            say("=");
            say_status(GdipSetImagePalette(image, palette));
            say_status(GdipBitmapLockBits(image, NULL, 6, 0x00021005, &data));
            say_status(GdipBitmapUnlockBits(image, &data));
            GdipBitmapLockBits(image, NULL, 1, FORMAT[i], &whole);
            say(" ");
            say_hex(digest(&whole, bits_of(FORMAT[i])));
            say(" ");
            say_bytes(whole.scan0, 256);
            GdipBitmapUnlockBits(image, &whole);
            end_line();
            GdipDisposeImage(image);
        }
    }
}

void entry(void) {
    DWORD token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    say("gdipconv: start\r\n");
    token = gp_start();
    every_pair();
    every_color();
    every_alpha();
    every_word();
    own_palettes();
    GdiplusShutdown(token);
    say("gdipconv: end\r\n");
    gp_flush();
    ExitProcess(42);
}
