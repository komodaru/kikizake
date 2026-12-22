/*
 * GDI+ の絵の筆での塗りの格子と、描く先の色の並びを一度 32 ビットへ直して塗る絵の、塗らない画素の格子。
 */
#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdippaint.h"

IMPORT DWORD WINAPI GdipCreateTexture(GPOBJ image, int wrap, GPOBJ *made);
IMPORT DWORD WINAPI GdipTranslateTextureTransform(GPOBJ brush, REAL x, REAL y, int order);

static GPOBJ solid(DWORD color) {
    GPOBJ made = NULL;
    GdipCreateSolidFill(color, &made);
    return made;
}

/* 絵の筆の敷き方と平行移動。 */
static void tiles(void) {
    static const REAL MOVE[7][2] = {
        {0, 0}, {ONE, 0x40000000}, {0xc0400000, 0xbf800000}, {0x42c80000, 0xc3480000}, {0x3f000000, 0}, {0x3c000000, 0}, {0x35800000, 0},
    };
    int wrap, move, y, x, mode;
    for (wrap = 0; wrap <= 4; wrap++) {
        for (move = 0; move < 7; move++) {
            for (mode = 3; mode <= 4; mode++) {
                GPOBJ image = new_bitmap(3, 2, ARGB), brush = NULL;
                gp_seed = (DWORD)(wrap * 10 + move);
                for (y = 0; y < 2; y++) {
                    for (x = 0; x < 3; x++) {
                        GdipBitmapSetPixel(image, x, y, next_random() << 16 | next_random());
                    }
                }
                GdipCreateTexture(image, wrap, &brush);
                GdipDisposeImage(image);
                GdipTranslateTextureTransform(brush, MOVE[move][0], MOVE[move][1], 0);
                open_canvas(ARGB, 9, 6, 0);
                GdipSetSmoothingMode(painter, mode);
                /* 絵の筆は、描く先の原点では動かない。 */
                GdipSetRenderingOrigin(painter, 1, 1);
                say("tile ");
                say_dec((DWORD)wrap);
                say(" ");
                say_dec((DWORD)mode);
                say_words(MOVE[move], 2);
                say("=");
                say_status(GdipFillRectangleI(painter, brush, 0, 0, 9, 6));
                say_canvas(0, 1);
                close_canvas();
                GdipDeleteBrush(brush);
            }
        }
    }
}

/* 長さの単位と倍率を替えたときの、絵の筆の大きさ。 */
static void scaled(void) {
    static const DWORD CELLS[4] = {0xff102030, 0xff80a0c0, 0xffe01040, 0xff20ff60};
    int unit;
    for (unit = 0; unit <= 6; unit++) {
        GPOBJ image, brush = NULL;
        int i;
        if (unit == 1) {
            continue;
        }
        image = new_bitmap(2, 2, ARGB);
        for (i = 0; i < 4; i++) {
            GdipBitmapSetPixel(image, i & 1, i >> 1, CELLS[i]);
        }
        GdipCreateTexture(image, 0, &brush);
        GdipDisposeImage(image);
        open_canvas(ARGB, 8, 5, 0);
        GdipSetPageUnit(painter, unit);
        say("scaled ");
        say_dec((DWORD)unit);
        say("=");
        say_status(GdipFillRectangleI(painter, brush, 0, 0, 8, 5));
        say_canvas(0, 1);
        close_canvas();
        GdipDeleteBrush(brush);
    }
}

/* 塗る長方形と、描く先の全体が書き直されるか。 */
static void rewrites(void) {
    static const int BOX[19][4] = {
        {1, 1, 2, 1}, {-3, 0, 2, 2}, {-2, 0, 2, 2}, {-1, 0, 1, 2}, {5, 0, 2, 2}, {4, 0, 2, 2}, {6, 0, 2, 2}, {0, -3, 2, 2},
        {0, -2, 2, 2}, {0, -1, 2, 1}, {0, 3, 2, 2}, {0, 2, 2, 2}, {0, 4, 2, 2}, {1, 1, 0, 1}, {1, 1, 1, -1}, {-9, -9, 30, 30},
        {1, 1, 1, 0}, {1, 1, 0, 0}, {2, 1, -1, 1},
    };
    static const DWORD FORMS[7] = {0x00030101, 0x00030402, 0x00030803, 0x0010300c, 0x0034400d, 0x001c400e, 0x00021005};
    static const DWORD COLOR[2] = {0xff204080, 0x00000000};
    int f, b, c, mode;
    for (f = 0; f < 7; f++) {
        for (b = 0; b < 19; b++) {
            for (c = 0; c < 2; c++) {
                for (mode = 3; mode <= 4; mode++) {
                    GPOBJ brush = solid(COLOR[c]);
                    gp_seed = (DWORD)(f * 50 + b);
                    open_canvas(FORMS[f], 5, 3, 0xff);
                    GdipSetSmoothingMode(painter, mode);
                    say("rewrite");
                    say_words(&FORMS[f], 1);
                    say(" ");
                    say_dec((DWORD)b);
                    say(" ");
                    say_dec((DWORD)c);
                    say(" ");
                    say_dec((DWORD)mode);
                    say("=");
                    say_status(GdipFillRectangleI(painter, brush, BOX[b][0], BOX[b][1], BOX[b][2], BOX[b][3]));
                    say_canvas(0, 1);
                    close_canvas();
                    GdipDeleteBrush(brush);
                }
            }
        }
    }
}

/* 小さい絵の中を、縁を滑らかにして、半画素ずらして塗る。塗る画素が一つも無い場合を含む。 */
static void slivers(void) {
    static const DWORD FORMS[2] = {0x00030803, 0x0034400d};
    static const REAL BOX[8][4] = {
        {0xbf000000, 0, 0x3d000000, ONE}, {0x3f700000, 0, 0x3d800000, ONE}, {0x3f700000, 0, 0x3c800000, ONE}, {0, 0x3f600000, ONE, 0x3d000000},
        {0x40900000, 0, ONE, ONE}, {0x40980000, 0, ONE, ONE}, {0xbf800000, 0, 0x3f000000, ONE}, {0xbf800000, 0, 0x3f200000, ONE},
    };
    int f, b, mode;
    for (f = 0; f < 2; f++) {
        for (b = 0; b < 8; b++) {
            for (mode = 3; mode <= 5; mode++) {
                GPOBJ brush = solid(0xff204080);
                gp_seed = (DWORD)(f * 50 + b);
                open_canvas(FORMS[f], 5, 2, 0xff);
                GdipSetSmoothingMode(painter, mode);
                say("sliver ");
                say_dec((DWORD)f);
                say(" ");
                say_dec((DWORD)b);
                say(" ");
                say_dec((DWORD)mode);
                say("=");
                say_status(GdipFillRectangle(painter, brush, BOX[b][0], BOX[b][1], BOX[b][2], BOX[b][3]));
                say_canvas(0, 1);
                close_canvas();
                GdipDeleteBrush(brush);
            }
        }
    }
}

/* 描く先の色の表を替えた絵。 */
static void palettes(void) {
    static const DWORD FORMS[3] = {0x00030101, 0x00030402, 0x00030803};
    static DWORD palette[2 + 256];
    int f, q, i, count;
    for (f = 0; f < 3; f++) {
        for (count = 1; count <= 256; count *= 2) {
            if (count > 1 << (FORMS[f] >> 8 & 0xffu)) {
                break;
            }
            for (q = 0; q <= 2; q += 2) {
                GPOBJ brush = solid(0x80c04020);
                gp_seed = (DWORD)(f * 50 + count);
                palette[0] = 0;
                palette[1] = (DWORD)count;
                for (i = 0; i < count; i++) {
                    palette[2 + i] = next_random() << 16 | next_random();
                }
                open_canvas(FORMS[f], 9, 3, 0xff);
                GdipSetImagePalette(canvas, palette);
                GdipSetCompositingQuality(painter, q);
                say("palette ");
                say_dec((DWORD)f);
                say(" ");
                say_dec((DWORD)count);
                say(" ");
                say_dec((DWORD)q);
                say("=");
                say_status(GdipFillRectangleI(painter, brush, 2, 1, 5, 2));
                say_canvas(0, 1);
                close_canvas();
                GdipDeleteBrush(brush);
            }
        }
    }
}

/* 画素を分け合う絵の片方へ描く。 */
static void shared(void) {
    GPOBJ image = new_bitmap(3, 1, ARGB), twin = NULL, brush = solid(0xff204080);
    DWORD color = 0;
    GdipBitmapSetPixel(image, 0, 0, 0xffabcdef);
    GdipCloneImage(image, &twin);
    GdipGetImageGraphicsContext(image, &painter);
    refused("shared", GdipFillRectangleI(painter, brush, 0, 0, 2, 1));
    refused("shared_image", GdipBitmapGetPixel(image, 0, 0, &color));
    say("shared_image_color=");
    say_hex(color);
    end_line();
    refused("shared_twin", GdipBitmapGetPixel(twin, 0, 0, &color));
    say("shared_twin_color=");
    say_hex(color);
    end_line();
    GdipDeleteGraphics(painter);
    GdipDisposeImage(image);
    GdipDisposeImage(twin);
    GdipDeleteBrush(brush);
}

void entry(void) {
    DWORD token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    SetLastError(MARK);
    token = gp_start();
    tiles();
    scaled();
    rewrites();
    slivers();
    palettes();
    shared();
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
