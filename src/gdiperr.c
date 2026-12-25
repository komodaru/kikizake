#include "gdiplus.h"
#include "wicfiles.h"

typedef unsigned char PIXEL_BYTE;

IMPORT DWORD WINAPI GdipLoadImageFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipGetImageType(GPOBJ image, DWORD *type);
IMPORT DWORD WINAPI GdipGetImageRawFormat(GPOBJ image, DWORD *guid);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
IMPORT DWORD WINAPI GdipGetImageWidth(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageHeight(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageFlags(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageHorizontalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImageVerticalResolution(GPOBJ image, DWORD *value);
IMPORT DWORD WINAPI GdipGetImagePaletteSize(GPOBJ image, int *value);
IMPORT DWORD WINAPI GdipGetImagePalette(GPOBJ image, DWORD *palette, int size);
IMPORT DWORD WINAPI GdipBitmapGetPixel(GPOBJ image, int x, int y, DWORD *color);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT long WINAPI CreateStreamOnHGlobal(void *memory, DWORD delete_on_release, void **stream);
IMPORT void *WINAPI GlobalAlloc(unsigned flags, DWORD size);
IMPORT void *WINAPI GlobalLock(void *memory);
IMPORT BOOL WINAPI GlobalUnlock(void *memory);


IMPORT DWORD WINAPI GdipCreateBitmapFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipCreateBitmapFromStreamICM(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipLoadImageFromStreamICM(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipLoadImageFromFile(const unsigned short *name, GPOBJ *image);
IMPORT DWORD WINAPI GdipCreateBitmapFromFile(const unsigned short *name, GPOBJ *image);
IMPORT void *WINAPI CreateFileW(const unsigned short *name, DWORD access, DWORD share, void *a, DWORD disposition, DWORD flags, void *t);
IMPORT BOOL WINAPI DeleteFileW(const unsigned short *name);
IMPORT BOOL WINAPI CloseHandle(void *h);

typedef struct { const struct vt *lpVtbl; } STREAM;
struct vt {
    long(WINAPI *qi)(STREAM *, const void *, void **);
    DWORD(WINAPI *addref)(STREAM *);
    DWORD(WINAPI *release)(STREAM *);
    long(WINAPI *read)(STREAM *, void *, DWORD, DWORD *);
    void *write;
    long(WINAPI *seek)(STREAM *, long long, DWORD, unsigned long long *);
};

static STREAM *stream_of(const unsigned char *data, DWORD size) {
    void *block = GlobalAlloc(2, size), *stream = NULL;
    unsigned char *to = GlobalLock(block);
    DWORD i;
    for (i = 0; i < size; i++) {
        to[i] = data[i];
    }
    GlobalUnlock(block);
    CreateStreamOnHGlobal(block, 1, &stream);
    return stream;
}

static DWORD refs(STREAM *s) {
    s->lpVtbl->addref(s);
    return s->lpVtbl->release(s);
}

static void at(STREAM *s) {
    unsigned long long p = 0;
    s->lpVtbl->seek(s, 0, 1, &p);
    say(" at=");
    say_dec((DWORD)p);
}

static void tried(const char *name, const unsigned char *data, DWORD size) {
    DWORD v = UNSET;
    GPOBJ image = (GPOBJ)(SIZE_T)UNSET;
    STREAM *stream = stream_of(data, size);
    say(name);
    say(" load=");
    SetLastError(MARK);
    say_status(GdipLoadImageFromStream(stream, &image));
    say(" image=");
    say_dec(image != NULL && image != (GPOBJ)(SIZE_T)UNSET);
    say(" refs=");
    say_dec(refs(stream));
    at(stream);
    if (image != NULL && image != (GPOBJ)(SIZE_T)UNSET) {
        GdipDisposeImage(image);
        say(" after=");
        say_dec(refs(stream));
    }
    stream->lpVtbl->release(stream);
    stream = stream_of(data, size);
    image = (GPOBJ)(SIZE_T)UNSET;
    say(" bitmap=");
    say_status(GdipCreateBitmapFromStream(stream, &image));
    say(" image=");
    say_dec(image != NULL && image != (GPOBJ)(SIZE_T)UNSET);
    say(" refs=");
    say_dec(refs(stream));
    if (image != NULL && image != (GPOBJ)(SIZE_T)UNSET) {
        GdipGetImagePixelFormat(image, &v);
        say(" fmt=");
        say_hex(v);
        GdipDisposeImage(image);
    }
    stream->lpVtbl->release(stream);
    end_line();
    gp_flush();
}

static void file(const char *name, const unsigned short *path) {
    GPOBJ image = (GPOBJ)(SIZE_T)UNSET;
    say(name);
    say(" load=");
    SetLastError(MARK);
    say_status(GdipLoadImageFromFile(path, &image));
    say(" image=");
    say_dec(image != NULL && image != (GPOBJ)(SIZE_T)UNSET);
    if (image != NULL && image != (GPOBJ)(SIZE_T)UNSET) {
        say(" delete=");
        SetLastError(MARK);
        say_dec(DeleteFileW(path));
        say(":");
        say_dec(GetLastError());
        GdipDisposeImage(image);
        say(" delete=");
        say_dec(DeleteFileW(path));
    }
    end_line();
    gp_flush();
}

static void make(const unsigned short *path, const unsigned char *data, DWORD size) {
    void *h = CreateFileW(path, 0x40000000u, 0, NULL, 2, 0x80, NULL);
    DWORD written;
    WriteFile(h, data, size, &written, NULL);
    CloseHandle(h);
}

void entry(void) {
    static unsigned char junk[64];
    static const unsigned short good[] = {'a', '.', 'b', 'm', 'p', 0}, bad[] = {'j', '.', 'b', 'm', 'p', 0}, none[] = {'n', 0}, empty[] = {0};
    static const DWORD cut[] = {1, 2, 4, 8, 20, 54, 60, 117};
    DWORD token, i, at_ = 0, k;
    GPOBJ image;
    STREAM *stream;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    stream = stream_of(small, 118);
    image = (GPOBJ)(SIZE_T)UNSET;
    say("early=");
    say_dec(GdipLoadImageFromStream(stream, &image));
    say(" file=");
    say_dec(GdipLoadImageFromFile(none, &image));
    say(" image=");
    say_hex((DWORD)(SIZE_T)image);
    end_line();
    token = gp_start();
    say("null=");
    say_dec(GdipLoadImageFromStream(NULL, &image));
    say(" ");
    say_dec(GdipLoadImageFromStream(stream, NULL));
    say(" ");
    say_dec(GdipCreateBitmapFromStream(NULL, &image));
    say(" ");
    say_dec(GdipCreateBitmapFromStream(stream, NULL));
    say(" ");
    say_dec(GdipLoadImageFromFile(NULL, &image));
    say(" ");
    say_dec(GdipLoadImageFromFile(good, NULL));
    say(" image=");
    say_hex((DWORD)(SIZE_T)image);
    end_line();
    say("icm=");
    say_dec(GdipLoadImageFromStreamICM(stream, &image));
    say(" ");
    say_dec(GdipCreateBitmapFromStreamICM(stream, &image));
    at(stream);
    end_line();
    tried("junk", junk, 64);
    tried("empty", junk, 0);
    for (k = 0; k < sizeof files / sizeof files[0]; k++) {
        for (i = 0; i < sizeof cut / sizeof cut[0]; i++) {
            if (cut[i] < files[k].size) {
                say_dec(cut[i]);
                say(":");
                tried(files[k].name, small + at_, cut[i]);
            }
        }
        say("all:");
        tried(files[k].name, small + at_, files[k].size);
        say("half:");
        tried(files[k].name, small + at_, files[k].size / 2);
        say("last:");
        tried(files[k].name, small + at_, files[k].size - 1);
        at_ += files[k].size;
    }
    make(good, small, 118);
    make(bad, junk, 64);
    file("good", good);
    file("bad", bad);
    file("none", none);
    file("empty", empty);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
