/*
 * GDI+ の絵の写し (GdipCloneImage) が画素を分け合う間と、分かれるときの格子。大きさが負の絵と、大きすぎる絵。
 */
#include "gdiplus.h"
#include "gdipbmp.h"

IMPORT DWORD WINAPI GdipCloneImage(GPOBJ image, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImageDimension(GPOBJ image, REAL *width, REAL *height);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *width);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *flags);

#define STRIDE 32
static PIXEL_BYTE given[STRIDE * 4 + 64];

static GPOBJ lend(DWORD format) {
    GPOBJ image = NULL;
    DWORD i;
    for (i = 0; i < sizeof given; i++) {
        given[i] = (PIXEL_BYTE)(i * 7 + 1);
    }
    GdipCreateBitmapFromScan0(5, 4, STRIDE, format, given, &image);
    return image;
}

static GPOBJ copy_of(GPOBJ image) {
    GPOBJ copy = NULL;
    refused("clone", GdipCloneImage(image, &copy));
    return copy;
}

static void show(const char *name, GPOBJ image) {
    DWORD color = UNSET, status = GdipBitmapGetPixel(image, 0, 0, &color);
    say(name);
    say(" ");
    say_status(status);
    say_words(&color, 1);
    end_line();
}

static void lock(const char *name, GPOBJ image, DWORD flags, DWORD format, BITMAPDATA *data) {
    DWORD status;
    data->scan0 = NULL;
    data->stride = 0;
    status = GdipBitmapLockBits(image, NULL, flags, format, data);
    say(name);
    say(" ");
    say_status(status);
    say_words((const DWORD *)&data->stride, 1);
    say(data->scan0 == given ? " given" : (data->scan0 == NULL ? " null" : " other"));
    if (status == 0 && data->scan0 != NULL) {
        say(" ");
        say_bytes(data->scan0, 8);
    }
    end_line();
}

static void shares(DWORD format) {
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0}, other = {0, 0, 0, 0, NULL, 0};
    static DWORD palette[20] = {9, 2, 0xff112233, 0xff445566};
    GPOBJ image, copy, third;
    int size = -1;
    say("share ");
    say_hex(format);
    end_line();
    /* 元に書く。 */
    image = lend(format);
    copy = copy_of(image);
    refused("set.source", GdipBitmapSetPixel(image, 0, 0, 0xff102030));
    show("source", image);
    show("copy", copy);
    say_bytes(given, 8);
    end_line();
    lock("source", image, 1, format, &data);
    lock("copy", copy, 1, format, &other);
    refused("unlock", GdipBitmapUnlockBits(image, &data));
    refused("unlock", GdipBitmapUnlockBits(copy, &other));
    GdipDisposeImage(copy);
    GdipDisposeImage(image);
    /* 写しに書く。 */
    image = lend(format);
    copy = copy_of(image);
    refused("set.copy", GdipBitmapSetPixel(copy, 0, 0, 0xff102030));
    show("source", image);
    show("copy", copy);
    say_bytes(given, 8);
    end_line();
    GdipDisposeImage(image);
    GdipDisposeImage(copy);
    /* 読むために借りる。 */
    image = lend(format);
    copy = copy_of(image);
    lock("read.source", image, 1, format, &data);
    lock("read.copy", copy, 1, format, &other);
    refused("unlock.source", GdipBitmapUnlockBits(image, &data));
    refused("unlock.copy", GdipBitmapUnlockBits(copy, &other));
    lock("write.source", image, 2, format, &data);
    lock("write.copy", copy, 2, format, &other);
    refused("unlock.source", GdipBitmapUnlockBits(image, &data));
    refused("unlock.copy", GdipBitmapUnlockBits(copy, &other));
    GdipDisposeImage(image);
    GdipDisposeImage(copy);
    /* 印ごとに、分かれるか。 */
    {
        DWORD flags;
        for (flags = 0; flags < 4; flags++) {
            image = lend(format);
            copy = copy_of(image);
            lock("flags.source", image, flags, format, &data);
            lock("flags.copy", copy, 1, format, &other);
            GdipBitmapUnlockBits(image, &data);
            GdipBitmapUnlockBits(copy, &other);
            GdipDisposeImage(image);
            GdipDisposeImage(copy);
        }
    }
    /* 拒まれた書き込みでも分かれるか。 */
    image = lend(format);
    copy = copy_of(image);
    {
        static const int BAD[4] = {0, 0, 9, 9};
        refused("bad.set", GdipBitmapSetPixel(image, 9, 9, 0));
        refused("bad.lock", GdipBitmapLockBits(image, BAD, 2, format, &data));
        refused("bad.format", GdipBitmapLockBits(image, NULL, 2, 0, &data));
    }
    given[1] = 0x77;
    show("source", image);
    show("copy", copy);
    lock("source", image, 1, format, &data);
    GdipBitmapUnlockBits(image, &data);
    GdipDisposeImage(image);
    /* 残った一つに書く。 */
    refused("set.last", GdipBitmapSetPixel(copy, 0, 0, 0xff102030));
    lock("last", copy, 1, format, &data);
    GdipBitmapUnlockBits(copy, &data);
    GdipDisposeImage(copy);
    /* 書くために借りた絵の写し。 */
    image = lend(format);
    lock("write", image, 2, format, &data);
    copy = copy_of(image);
    third = copy_of(copy);
    refused("busy.set", GdipBitmapSetPixel(copy, 0, 0, 0xff102030));
    lock("busy.write", copy, 2, format, &other);
    lock("busy.read", copy, 1, format, &other);
    refused("busy.unlock_copy", GdipBitmapUnlockBits(copy, &data));
    refused("busy.unlock_source", GdipBitmapUnlockBits(image, &data));
    refused("busy.unlock_third", GdipBitmapUnlockBits(third, &data));
    show("source", image);
    show("copy", copy);
    GdipDisposeImage(third);
    GdipDisposeImage(image);
    GdipDisposeImage(copy);
    /* 色の並びを替えて借りた絵の写し。 */
    image = lend(format);
    lock("turn", image, 3, 0x00021808, &data);
    copy = copy_of(image);
    refused("turn.dispose_source", GdipDisposeImage(image));
    data.scan0[0] = 0x55;
    refused("turn.unlock_copy", GdipBitmapUnlockBits(copy, &data));
    show("copy", copy);
    say_bytes(given, 8);
    end_line();
    GdipDisposeImage(copy);
    /* パレット。 */
    image = lend(format);
    copy = copy_of(image);
    refused("palette.set", GdipSetImagePalette(copy, palette));
    GdipBitmapGetPixel(copy, 0, 0, (DWORD *)&size);
    show("source", image);
    show("copy", copy);
    lock("source", image, 1, format, &data);
    lock("copy", copy, 1, format, &other);
    GdipBitmapUnlockBits(image, &data);
    GdipBitmapUnlockBits(copy, &other);
    {
        DWORD word = 0;
        refused("copy.flags", GdipGetImageFlags(copy, &word));
        say_words(&word, 1);
        end_line();
    }
    GdipDisposeImage(image);
    GdipDisposeImage(copy);
}

/* 一つだけの絵は、自分の画素か呼び元の画素に書く。 */
static void owned(void) {
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0}, other = {0, 0, 0, 0, NULL, 0};
    GPOBJ image = new_bitmap(5, 4, ARGB), copy;
    lock("own", image, 3, ARGB, &data);
    GdipBitmapUnlockBits(image, &data);
    lock("own.again", image, 1, ARGB, &other);
    say(data.scan0 == other.scan0 ? "same" : "moved");
    end_line();
    GdipBitmapUnlockBits(image, &other);
    copy = copy_of(image);
    lock("own.copy", copy, 1, ARGB, &other);
    say(data.scan0 == other.scan0 ? "same" : "moved");
    end_line();
    GdipBitmapUnlockBits(copy, &other);
    lock("own.source_write", image, 2, ARGB, &other);
    say(data.scan0 == other.scan0 ? "same" : "moved");
    end_line();
    GdipBitmapUnlockBits(image, &other);
    lock("own.copy", copy, 1, ARGB, &other);
    say(data.scan0 == other.scan0 ? "same" : "moved");
    end_line();
    GdipBitmapUnlockBits(copy, &other);
    GdipDisposeImage(copy);
    GdipDisposeImage(image);
}

/* 向きの負の行の幅の絵を分ける。 */
static void upside(void) {
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0};
    GPOBJ image = NULL, copy;
    lend(ARGB);
    GdipCreateBitmapFromScan0(5, 4, -STRIDE, ARGB, given + 3 * STRIDE, &image);
    copy = copy_of(image);
    refused("upside.set", GdipBitmapSetPixel(copy, 4, 3, 0xff102030));
    lock("upside", copy, 1, ARGB, &data);
    say_bytes(data.scan0, 80);
    end_line();
    GdipBitmapUnlockBits(copy, &data);
    GdipDisposeImage(copy);
    GdipDisposeImage(image);
}

static void negative(int width, int height) {
    GPOBJ image = NULL, copy = NULL;
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0};
    DWORD words[2] = {UNSET, UNSET}, i;
    static PIXEL_BYTE room[256];
    say("negative ");
    say_hex((DWORD)width);
    say(" ");
    say_hex((DWORD)height);
    refused("", GdipCreateBitmapFromScan0(width, height, STRIDE, ARGB, given, &image));
    refused("dimension", GdipGetImageDimension(image, words, words + 1));
    say_words(words, 2);
    refused(" width", GdipGetImageWidth(image, words));
    say_words(words, 1);
    end_line();
    show("get", image);
    refused("set", GdipBitmapSetPixel(image, 0, 0, 0));
    refused("whole", GdipBitmapLockBits(image, NULL, 1, ARGB, &data));
    say_words((const DWORD *)&data, 4);
    refused("", GdipBitmapUnlockBits(image, &data));
    for (i = 0; i < sizeof room; i++) {
        room[i] = 0xee;
    }
    data.scan0 = room + 128;
    data.stride = 16;
    refused("mine", GdipBitmapLockBits(image, NULL, 5, 0x00021808, &data));
    say_words((const DWORD *)&data, 4);
    refused("", GdipBitmapUnlockBits(image, &data));
    say_bytes(room, 256);
    end_line();
    refused("turn", GdipBitmapLockBits(image, NULL, 1, 0x00021808, &data));
    say_words((const DWORD *)&data, 4);
    refused("", GdipBitmapUnlockBits(image, &data));
    refused("clone", GdipCloneImage(image, &copy));
    refused("clone.write", GdipBitmapLockBits(copy, NULL, 2, ARGB, &data));
    say_words((const DWORD *)&data, 4);
    refused("", GdipBitmapUnlockBits(copy, &data));
    refused("clone.dispose", GdipDisposeImage(copy));
    refused("dispose", GdipDisposeImage(image));
}

static void sizes(void) {
    static const int BIG[10][2] = {{2147483647, 1}, {1, 2147483647}, {65536, 65536}, {0x20000000, 1}, {0x1fffffff, 1}, {0x40000000, 1}, {32768, 16384}, {46341, 46341}, {0x3fffffff, 2}, {0x7ffffff, 1}};
    static const DWORD FLAGS[12] = {0x10, 0x18, 0x20, 0x40, 0x80, 0xff, 0x100, 0x1000, 0x8000, 0xffff, 0x10000, 0x80000001};
    static const DWORD KINDS[4] = {0x00030101, 0x00030803, ARGB, 0x0034400d};
    DWORD i, j;
    BITMAPDATA data = {0, 0, 0, 0, NULL, 0};
    GPOBJ image;
    for (i = 0; i < 10; i++) {
        for (j = 0; j < 4; j++) {
            image = (GPOBJ)UNSET;
            say("big ");
            say_hex((DWORD)BIG[i][0]);
            say(" ");
            say_hex((DWORD)BIG[i][1]);
            say(" ");
            say_hex(KINDS[j]);
            say("=");
            say_status(GdipCreateBitmapFromScan0(BIG[i][0], BIG[i][1], 0, KINDS[j], NULL, &image));
            say(image == NULL ? " null" : (image == (GPOBJ)UNSET ? " unset" : " made"));
            end_line();
            if (image != NULL && image != (GPOBJ)UNSET) {
                GdipDisposeImage(image);
            }
        }
    }
    image = new_bitmap(3, 3, ARGB);
    for (i = 0; i < 12; i++) {
        say("flag ");
        say_hex(FLAGS[i]);
        refused("", GdipBitmapLockBits(image, NULL, FLAGS[i], 0x00021808, &data));
        say_words(&data.reserved, 1);
        refused("", GdipBitmapUnlockBits(image, &data));
    }
    /* 書くだけの貸し出しの初めの中身。 */
    GdipBitmapSetPixel(image, 0, 0, 0xff123456);
    lock("first", image, 2, 0x00021808, &data);
    GdipBitmapUnlockBits(image, &data);
    lock("first", image, 0, 0x00021808, &data);
    GdipBitmapUnlockBits(image, &data);
    GdipDisposeImage(image);
}

void entry(void) {
    DWORD token;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    say("gdipshare: start\r\n");
    token = gp_start();
    shares(ARGB);
    shares(0x00030803);
    owned();
    upside();
    sizes();
    say("negative\r\n");
    negative(-1, 2);
    negative(2, -1);
    negative(-3, -2);
    GdiplusShutdown(token);
    say("gdipshare: end\r\n");
    gp_flush();
    ExitProcess(42);
}
