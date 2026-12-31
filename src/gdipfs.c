/* GDI+ が、呼び元の作った IStream から絵を読む時の呼び出しの順と引数を測るゲスト。 */
#include "gdiplus.h"
#include "wicfiles.h"
IMPORT DWORD WINAPI GdipLoadImageFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipCreateBitmapFromStream(void *stream, GPOBJ *image);
IMPORT DWORD WINAPI GdipDisposeImage(GPOBJ image);
IMPORT DWORD WINAPI GdipBitmapGetPixel(GPOBJ image, int x, int y, DWORD *color);
IMPORT DWORD WINAPI GdipGetImagePixelFormat(GPOBJ image, DWORD *format);
typedef struct MyStream { const void *vt; DWORD refs; const unsigned char *data; DWORD size, at; int noisy; } MyStream;
static void note(const char *n) { say(" "); say(n); }
static void num(DWORD v) { say(":"); say_dec(v); }
static long WINAPI my_qi(MyStream *s, const DWORD *iid, void **made) {
    note("qi"); say(":"); say_hex(iid[0]);
    if (iid[0] == 0 || iid[0] == 0x0000000c || iid[0] == 0x0c733a30) { *made = s; s->refs++; return 0; }
    *made = NULL; return (long)0x80004002;
}
static DWORD WINAPI my_addref(MyStream *s) { note("addref"); num(s->refs + 1); return ++s->refs; }
static DWORD WINAPI my_release(MyStream *s) { note("release"); num(s->refs - 1); return --s->refs; }
static long WINAPI my_read(MyStream *s, unsigned char *to, DWORD n, DWORD *got) {
    DWORD i, left = s->at < s->size ? s->size - s->at : 0, k = n < left ? n : left;
    note("read"); num(s->at); num(n); num(got != NULL);
    for (i = 0; i < k; i++) to[i] = s->data[s->at + i];
    s->at += k; if (got) *got = k; return 0;
}
static long WINAPI my_write(MyStream *s, const void *from, DWORD n, DWORD *did) { note("write"); (void)s; (void)from; (void)n; (void)did; return (long)0x80004001; }
static long WINAPI my_seek(MyStream *s, long long move, DWORD origin, unsigned long long *now) {
    long long base = origin == 0 ? 0 : origin == 1 ? s->at : s->size;
    note("seek"); num((DWORD)move); num(origin); num(now != NULL);
    s->at = (DWORD)(base + move); if (now) *now = s->at; return 0;
}
static long WINAPI my_setsize(MyStream *s, unsigned long long n) { note("setsize"); (void)s; (void)n; return (long)0x80004001; }
static long WINAPI my_copyto(MyStream *s, void *to, unsigned long long n, unsigned long long *r, unsigned long long *w) { note("copyto"); (void)s; (void)to; (void)n; (void)r; (void)w; return (long)0x80004001; }
static long WINAPI my_commit(MyStream *s, DWORD f) { note("commit"); (void)s; (void)f; return 0; }
static long WINAPI my_revert(MyStream *s) { note("revert"); (void)s; return 0; }
static long WINAPI my_lock(MyStream *s, unsigned long long a, unsigned long long b, DWORD t) { note("lock"); (void)s; (void)a; (void)b; (void)t; return (long)0x80030001; }
static long WINAPI my_stat(MyStream *s, DWORD *stat, DWORD flag) {
    int i; note("stat"); num(flag);
    for (i = 0; i < 18; i++) stat[i] = 0;
    stat[1] = 2; stat[2] = s->size; return 0;
}
static long WINAPI my_clone(MyStream *s, void **made) { note("clone"); (void)s; *made = NULL; return (long)0x80004001; }
static const void *const VT[] = {(void *)my_qi, (void *)my_addref, (void *)my_release, (void *)my_read, (void *)my_write, (void *)my_seek, (void *)my_setsize, (void *)my_copyto,
    (void *)my_commit, (void *)my_revert, (void *)my_lock, (void *)my_lock, (void *)my_stat, (void *)my_clone};
static void line_end(void) { end_line(); gp_flush(); }
void entry(void) {
    DWORD k, at_ = 0, token, v, s;
    int which;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    for (k = 0; k < sizeof files / sizeof files[0]; k++) {
        for (which = 0; which < 3; which++) {
            static MyStream stream;
            GPOBJ image = NULL;
            stream.vt = VT; stream.refs = 1; stream.data = small + at_; stream.size = files[k].size; stream.at = which == 2 ? 5 : 0;
            say(files[k].name); say(which == 1 ? " bitmap" : which == 2 ? " moved" : " image");
            s = which == 1 ? GdipCreateBitmapFromStream(&stream, &image) : GdipLoadImageFromStream(&stream, &image);
            say(" | load="); say_dec(s); say(" refs="); say_dec(stream.refs); say(" at="); say_dec(stream.at);
            line_end();
            if (s == 0) {
                say("  use");
                v = 0; s = GdipGetImagePixelFormat(image, &v); say(" | fmt="); say_hex(v);
                v = 0; s = GdipBitmapGetPixel(image, 1, 1, &v); say(" px="); say_dec(s); say(":"); say_hex(v);
                v = 0; s = GdipBitmapGetPixel(image, 0, 0, &v); say(" px="); say_dec(s); say(":"); say_hex(v);
                say(" refs="); say_dec(stream.refs); say(" at="); say_dec(stream.at);
                line_end();
                say("  dispose"); GdipDisposeImage(image); say(" | refs="); say_dec(stream.refs); say(" at="); say_dec(stream.at);
                line_end();
            }
        }
        at_ += files[k].size;
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
