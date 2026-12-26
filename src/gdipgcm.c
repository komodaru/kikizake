#include "gdiplus.h"
#include "gdipshow.h"
#include "stripfont.h"
#include "drawfont.h"
int _fltused = 0;
#define STRIPS 18
#define SPILLS 8
#define IMPORT __declspec(dllimport)
typedef long HRESULT;
typedef struct { DWORD a; WORD b, c; BYTE d[8]; } GUIDX;
typedef struct { int lsb; DWORD adv; int rsb; int tsb; DWORD advh; int bsb; int origin; } METRIC;
typedef unsigned short U;
IMPORT HRESULT __stdcall DWriteCreateFactory(DWORD type, const void *iid, void **factory);
IMPORT void *__stdcall AddFontMemResourceEx(void *font, DWORD size, void *reserved, DWORD *count);
IMPORT void *__stdcall CreateFontW(int h, int w, int e, int o, int weight, DWORD i, DWORD u, DWORD s, DWORD set, DWORD op, DWORD cp, DWORD q, DWORD pf, const U *face);
IMPORT void *__stdcall CreateCompatibleDC(void *dc);
IMPORT void *__stdcall SelectObject(void *dc, void *o);
static const GUIDX IID_F = {0xb859ee5a, 0xd838, 0x4b5b, {0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48}};
#define SLOT(o, n) ((*(void ***)(o))[n])
static unsigned char files[STRIPS][sizeof STRIPFONT];
static unsigned char drawn[SPILLS][sizeof DRAWFONT];

static void copied(unsigned char *to, const unsigned char *from, DWORD size) {
    DWORD i;
    for (i = 0; i < size; i++) {
        to[i] = from[i];
    }
}

/* 英字の大文字の、送り幅が `advance`、塗る所の右の端が `ink` の、`index` 番目の書体。 */
static GPOBJ strip(int index, int advance, int ink) {
    unsigned char *file = files[index];
    unsigned char *at;
    int i;
    copied(file, STRIPFONT, sizeof STRIPFONT);
    put_short(table(file, "hmtx") + 8, advance);
    at = table(file, "glyf");
    for (i = 0; i < 200; i++) {
        int step = (signed char)at[i] * 256 + at[i + 1];
        if (step == 100 || step == -100) {
            put_short(at + i, step < 0 ? -ink : ink);
            i++;
        }
    }
    at = table(file, "name");
    for (i = 0; i < 256; i++) {
        if (at[i] == 0 && at[i + 1] == '0' && at[i + 2] == 0 && at[i + 3] == '0') {
            at[i + 1] = (unsigned char)('0' + index / 10);
            at[i + 3] = (unsigned char)('0' + index % 10);
        }
    }
    return family_of(file, sizeof STRIPFONT);
}


void entry(void) {
    static const int WIDE[STRIPS][2] = {
        {936, 852}, {771, 141}, {1049, 1013}, {1143, 1173}, {1078, 1116}, {961, 1065}, {813, 883}, {751, 830}, {702, 489},
        {733, 654}, {811, 433}, {859, 733}, {1201, 1182}, {1295, 1240}, {752, 400}, {843, 400}, {1077, 400}, {1155, 400},
    };

    out = GetStdHandle(STD_OUTPUT_HANDLE);
    DWORD token = show_start();
    void *factory = 0, *interop = 0;
    DWriteCreateFactory(0, &IID_F, &factory);
    ((HRESULT(__stdcall *)(void *, void **))SLOT(factory, 17))(factory, &interop);
    int index, size, mode;
    for (index = 0; index < STRIPS; index++) {
        GPOBJ family = strip(index, WIDE[index][0], WIDE[index][1]);
        (void)family;
        DWORD count = 0;
        AddFontMemResourceEx(files[index], sizeof STRIPFONT, 0, &count);
        U name[32];
        GdipGetFamilyName(family, (void *)name, 0);
        for (size = 9; size < 34; size++) {
            void *dc = CreateCompatibleDC(0);
            SelectObject(dc, CreateFontW(-size, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0, name));
            void *face = 0;
            HRESULT hr = ((HRESULT(__stdcall *)(void *, void *, void **))SLOT(interop, 6))(interop, dc, &face);
            WORD glyph = 0;
            DWORD code = 'L';
            ((HRESULT(__stdcall *)(void *, const DWORD *, DWORD, WORD *))SLOT(face, 11))(face, &code, 1, &glyph);
            say("gcm ");
            say_dec(WIDE[index][0]); say(" ");
            say_dec(WIDE[index][1]); say(" ");
            say_dec(size); say(" g="); say_dec(glyph);
            for (mode = 0; mode < 2; mode++) {
                METRIC m;
                union { float f; DWORD d; } em, ppd;
                em.f = (float)size; ppd.f = 1.0f;
                ((HRESULT(__stdcall *)(void *, DWORD, DWORD, const void *, int, const WORD *, DWORD, METRIC *, int))SLOT(face, 17))(face, em.d, ppd.d, 0, mode, &glyph, 1, &m, 0);
                say(" "); say_dec((DWORD)m.lsb); say(" "); say_dec(m.adv); say(" "); say_dec((DWORD)m.rsb);
            }
            end_line();
        }
    }
    gp_flush();
    ExitProcess(42);
}
