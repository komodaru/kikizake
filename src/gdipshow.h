/*
 * GdipDrawString の描いた画素を書くゲストが共に使う絵。gdiplus.h の後に取り込む。
 *
 * 一つの場合は一行: 名前、状態、背景と違う画素の範囲 (左 上 右 下)、範囲の画素のハッシュ。SHOWN を定めて作ると、続けて画素も書く。
 */
#ifndef SAKE_GUEST_GDIPSHOW_H
#define SAKE_GUEST_GDIPSHOW_H

#include "gdipdraw.h"

#define WIDTH 240
#define HEIGHT 96
/* 滑らかさの指定の数。 */
#define HINTS 6

static DWORD pixels[HEIGHT][WIDTH];
static GPOBJ graphics, black;

/* 並び `format` の絵を描く先にし、画素を全て `back` にする。 */
static inline void canvas(DWORD format, DWORD back) {
    static DWORD shown;
    static GPOBJ image;
    int x;
    int y;
    for (y = 0; y < HEIGHT; y++) {
        for (x = 0; x < WIDTH; x++) {
            pixels[y][x] = back;
        }
    }
    if (shown == format) {
        return;
    }
    shown = format;
    if (graphics != NULL) {
        GdipDeleteGraphics(graphics);
        GdipDisposeImage(image);
    }
    GdipCreateBitmapFromScan0(WIDTH, HEIGHT, WIDTH * 4, format, (PIXEL_BYTE *)pixels, &image);
    GdipGetImageGraphicsContext(image, &graphics);
    GdipSetPageUnit(graphics, PIXELS);
}

/* 描いた状態と、`back` と違う画素の範囲と中身。 */
static inline void tell(DWORD status, DWORD back) {
    int left = WIDTH;
    int right = 0;
    int top = HEIGHT;
    int bottom = 0;
    DWORD hash = 0x811c9dc5u;
    int x;
    int y;
    for (y = 0; y < HEIGHT; y++) {
        for (x = 0; x < WIDTH; x++) {
            if (pixels[y][x] != back) {
                left = x < left ? x : left;
                right = x >= right ? x + 1 : right;
                top = y < top ? y : top;
                bottom = y + 1;
            }
        }
    }
    say("=");
    /* Windows は、中の表を初めて作るか広げるときだけ、最後のエラーを 0 にする。いつ広げるかは答えでないので見ない。 */
    SetLastError(MARK);
    say_status(status);
    if (right == 0) {
        end_line();
        return;
    }
    for (y = top; y < bottom; y++) {
        for (x = left; x < right; x++) {
            hash = (hash ^ pixels[y][x]) * 0x01000193u;
            hash ^= hash >> 15;
        }
    }
    say(" ");
    say_dec((DWORD)left);
    say(" ");
    say_dec((DWORD)top);
    say(" ");
    say_dec((DWORD)right);
    say(" ");
    say_dec((DWORD)bottom);
    say(" ");
    say_hex(hash);
    end_line();
    for (y = top; y < bottom; y++) {
        say("|");
        for (x = left; x < right; x++) {
            DWORD p = pixels[y][x];
            if (p == back) { say("."); }
            else if (p == BLACK) { say("#"); }
            else if (p >> 24 == 255 && (p & 255) == (p >> 8 & 255) && (p & 255) == (p >> 16 & 255)) { static const char H[] = "0123456789abcdef"; char c[3]; c[0] = H[p >> 4 & 15]; c[1] = H[p & 15]; c[2] = 0; say(c); }
            else { say("("); say_hex(p); say(")"); }
        }
        end_line();
    }
}

/* 白い絵に黒で描いた答え。 */
static inline void one(const char *name, DWORD major, DWORD minor, const U16 *text, GPOBJ font, const REAL *rect, GPOBJ format, int hint) {
    DWORD status;
    canvas(ARGB, WHITE);
    GdipSetTextRenderingHint(graphics, hint);
    status = GdipDrawString(graphics, text, -1, font, rect, format, black);
    say(name);
    say(" ");
    say_dec(major);
    say(" ");
    say_dec(minor);
    say(" ");
    say_dec((DWORD)hint);
    tell(status, WHITE);
}

static inline GPOBJ new_font(GPOBJ family, REAL size) {
    GPOBJ font = NULL;
    GdipCreateFont(family, size, 0, PIXELS, &font);
    return font;
}

static inline GPOBJ named(const U16 *name) {
    GPOBJ family = NULL;
    GdipCreateFontFamilyFromName(name, NULL, &family);
    return family;
}

/* 答えを書く先を開き、GDI+ と黒い筆を作る。 */
static inline DWORD show_start(void) {
    DWORD token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    GdipCreateSolidFill(BLACK, &black);
    return token;
}

#endif
