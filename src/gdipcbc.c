/* GdipCloneBitmapArea の写しの旗と元の形式 (形式の組・全体か一部か)。 */
#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCloneBitmapAreaI(int x, int y, int w, int h, DWORD format, GPOBJ source, GPOBJ *made);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *v);
IMPORT DWORD WINAPI GdipGetImageRawFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipLoadImageFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipImageRotateFlip(GPOBJ image, int type);
IMPORT void *WINAPI SHCreateMemStream(const void *data, DWORD size);
#include "wicfiles.h"
#include "gdipimages.h"

static void flags_of(GPOBJ made) {
    DWORD v = 0, raw[4] = {0, 0, 0, 0}, f = 0;
    GdipGetImageFlags(made, &v);
    GdipGetImageRawFormat(made, raw);
    GdipGetImagePixelFormat(made, &f);
    say(" "); say_hex(v); say(":"); say_hex(raw[0] & 0xff); say(":"); say_hex(f);
}

static void row(GPOBJ image, int w, int h) {
    int i, part;
    for (part = 0; part < 2; part++) {
        say(part ? " part" : " full");
        for (i = 0; i < FORMATS; i++) {
            GPOBJ made = 0;
            DWORD s = GdipCloneBitmapAreaI(0, 0, part ? w - 1 : w, h, FORMAT[i], image, &made);
            if (s != 0) { say(" !"); say_dec(s); continue; }
            flags_of(made);
            GdipDisposeImage(made);
        }
    }
    end_line();
    gp_flush();
}

void entry(void) {
    DWORD token = gp_start(), i, at_ = 0;
    GPOBJ image = 0;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    for (i = 0; i < FORMATS; i++) {
        GPOBJ made = new_bitmap(4, 2, FORMAT[i]);
        say("new "); say_hex(FORMAT[i]);
        if (made == 0) { end_line(); continue; }
        flags_of(made);
        row(made, 4, 2);
        GdipImageRotateFlip(made, 4);
        say("flipped "); say_hex(FORMAT[i]); flags_of(made); row(made, 4, 2);
        GdipDisposeImage(made);
    }
    for (i = 0; i < sizeof files / sizeof files[0]; i++) {
        const char *n = files[i].name;
        void *stream = SHCreateMemStream(small + at_, files[i].size);
        at_ += files[i].size;
        if (GdipLoadImageFromStream(stream, &image) != 0) continue;
        say(n); flags_of(image); row(image, 2, 1);
        GdipBitmapSetPixel(image, 0, 0, 0xff010203);
        say(" set"); flags_of(image); row(image, 2, 1);
        GdipDisposeImage(image);
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
