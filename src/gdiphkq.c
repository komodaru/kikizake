/* GDI+ の DrawString で、送り幅の一定でない書体のアクセス キーの下線の画素を測るゲスト。 */
#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
IMPORT DWORD WINAPI GdipDeleteStringFormat(GPOBJ format);
#define W 320
#define H 96
static DWORD px[H][W];
static GPOBJ image, graphics, brush;
static void two(DWORD v){static const char D[]="0123456789abcdef";char t[3];t[0]=D[v>>4&15];t[1]=D[v&15];t[2]=0;say(t);}
static void blank(DWORD c){int x,y;for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=c;}
/* 白と違う画素の範囲と中身 */
static void dump(DWORD back,int color){
  int x,y,x0=W,x1=-1,y0=H,y1=-1;
  for(y=0;y<H;y++)for(x=0;x<W;x++)if(px[y][x]!=back){if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y;}
  if(x1<0){say(" none");end_line();return;}
  say(" ");say_dec(x0);say(" ");say_dec(y0);say(" ");say_dec(x1+1);say(" ");say_dec(y1+1);end_line();
  for(y=y0;y<=y1;y++){for(x=x0;x<=x1;x++){DWORD p=px[y][x];if(color==2){say(" ");two(p>>24);two(p>>16);two(p>>8);two(p);}else if(color){say(" ");two(p>>16);two(p>>8);two(p);}
     else if((p&255)==(p>>8&255)&&(p&255)==(p>>16&255))two(255-(p&255));else say("!!");}
   end_line();}
}
static void open_canvas(DWORD format){GdipCreateBitmapFromScan0(W,H,W*4,format,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);}
/* 書体、大きさ、位置、活字の並べ方、描き方、文章。 */
typedef struct { int face, size, align, typographic, hint, text; } Case;
static const Case CASES[] = {
    {0, 10, 0, 0, 1, 0}, {0, 10, 0, 0, 3, 1}, {0, 11, 0, 0, 1, 1}, {0, 11, 0, 0, 3, 2}, {0, 12, 0, 0, 1, 2}, {0, 12, 0, 0, 3, 0}, {0, 13, 0, 0, 1, 0}, {0, 13, 0, 0, 3, 1}, {0, 14, 0, 0, 1, 1}, {0, 14, 0, 0, 3, 2}, {0, 15, 0, 0, 1, 2}, {0, 15, 0, 0, 3, 0}, {0, 16, 0, 0, 1, 0}, {0, 16, 0, 0, 3, 1}, {0, 17, 0, 0, 1, 1}, {0, 17, 0, 0, 3, 2}, {0, 18, 0, 0, 1, 2}, {0, 18, 0, 0, 3, 0}, {0, 19, 0, 0, 1, 0}, {0, 19, 0, 0, 3, 1}, {0, 20, 0, 0, 1, 1}, {0, 20, 0, 0, 3, 2}, {0, 21, 0, 0, 1, 2}, {0, 21, 0, 0, 3, 0}, {0, 22, 0, 0, 1, 0}, {0, 22, 0, 0, 3, 1}, {0, 23, 0, 0, 1, 1}, {0, 23, 0, 0, 3, 2}, {0, 24, 0, 0, 1, 2}, {0, 24, 0, 0, 3, 0}, {0, 26, 0, 0, 1, 0}, {0, 26, 0, 0, 3, 1}, {0, 28, 0, 0, 1, 1}, {0, 28, 0, 0, 3, 2}, {0, 30, 0, 0, 1, 2}, {0, 30, 0, 0, 3, 0}, {0, 32, 0, 0, 1, 0}, {0, 32, 0, 0, 3, 1}, {0, 40, 0, 0, 1, 1}, {0, 40, 0, 0, 3, 2}, {0, 11, 0, 0, 0, 0}, {0, 11, 0, 0, 5, 2}, {0, 11, 0, 0, 4, 1}, {0, 11, 0, 0, 2, 2}, {0, 16, 0, 0, 0, 1}, {0, 16, 0, 0, 5, 0}, {0, 16, 0, 1, 4, 2}, {0, 16, 0, 0, 2, 0}, {0, 20, 0, 0, 0, 2}, {0, 20, 0, 0, 5, 1}, {0, 20, 0, 0, 4, 0}, {0, 20, 0, 0, 2, 1}, {0, 22, 0, 0, 0, 0}, {0, 22, 0, 0, 5, 2}, {0, 22, 0, 1, 4, 1}, {0, 22, 0, 0, 2, 2}, {0, 23, 0, 0, 0, 1}, {0, 23, 0, 0, 5, 0}, {0, 23, 0, 0, 4, 2}, {0, 23, 0, 0, 2, 0}, {0, 28, 0, 0, 0, 2}, {0, 28, 0, 0, 5, 1}, {0, 28, 0, 1, 4, 0}, {0, 28, 0, 0, 2, 1}, {1, 10, 0, 0, 1, 1}, {1, 10, 0, 0, 3, 2}, {1, 11, 0, 0, 1, 2}, {1, 11, 0, 0, 3, 0}, {1, 12, 0, 0, 1, 0}, {1, 12, 0, 0, 3, 1}, {1, 13, 0, 0, 1, 1}, {1, 13, 0, 0, 3, 2}, {1, 14, 0, 0, 1, 2}, {1, 14, 0, 0, 3, 0}, {1, 15, 0, 0, 1, 0}, {1, 15, 0, 0, 3, 1}, {1, 16, 0, 0, 1, 1}, {1, 16, 0, 0, 3, 2}, {1, 17, 0, 0, 1, 2}, {1, 17, 0, 0, 3, 0}, {1, 18, 0, 0, 1, 0}, {1, 18, 0, 0, 3, 1}, {1, 19, 0, 0, 1, 1}, {1, 19, 0, 0, 3, 2}, {1, 20, 0, 0, 1, 2}, {1, 20, 0, 0, 3, 0}, {1, 21, 0, 0, 1, 0}, {1, 21, 0, 0, 3, 1}, {1, 22, 0, 0, 1, 1}, {1, 22, 0, 0, 3, 2}, {1, 23, 0, 0, 1, 2}, {1, 23, 0, 0, 3, 0}, {1, 24, 0, 0, 1, 0}, {1, 24, 0, 0, 3, 1}, {1, 26, 0, 0, 1, 1}, {1, 26, 0, 0, 3, 2}, {1, 28, 0, 0, 1, 2}, {1, 28, 0, 0, 3, 0}, {1, 30, 0, 0, 1, 0}, {1, 30, 0, 0, 3, 1}, {1, 32, 0, 0, 1, 1}, {1, 32, 0, 0, 3, 2}, {1, 40, 0, 0, 1, 2}, {1, 40, 0, 0, 3, 0}, {1, 11, 0, 0, 0, 0}, {1, 11, 0, 0, 5, 2}, {1, 11, 0, 0, 4, 1}, {1, 11, 0, 0, 2, 2}, {1, 16, 0, 0, 0, 1}, {1, 16, 0, 0, 5, 0}, {1, 16, 0, 1, 4, 2}, {1, 16, 0, 0, 2, 0}, {1, 20, 0, 0, 0, 2}, {1, 20, 0, 0, 5, 1}, {1, 20, 0, 0, 4, 0}, {1, 20, 0, 0, 2, 1}, {1, 22, 0, 0, 0, 0}, {1, 22, 0, 0, 5, 2}, {1, 22, 0, 1, 4, 1}, {1, 22, 0, 0, 2, 2}, {1, 23, 0, 0, 0, 1}, {1, 23, 0, 0, 5, 0}, {1, 23, 0, 0, 4, 2}, {1, 23, 0, 0, 2, 0}, {1, 28, 0, 0, 0, 2}, {1, 28, 0, 0, 5, 1}, {1, 28, 0, 1, 4, 0}, {1, 28, 0, 0, 2, 1},
};
void entry(void) {
    static const U16 *const names[] = {u"MS PGothic", u"MS UI Gothic"};
    static const U16 *const text[] = {u"&File gjy", u"Sa&ve Wim as", u"Ex&it &Open"};
    GPOBJ family, font, format;
    DWORD token = gp_start();
    int k;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    open_canvas(0x26200a);
    GdipCreateSolidFill(0xff000000u, &brush);
    for (k = 0; k < (int)(sizeof(CASES) / sizeof(CASES[0])); k++) {
        const Case *c = &CASES[k];
        REAL at[4] = {0x41226666, 0x4124cccd, 0x430c0000, 0};
        GdipCreateFontFamilyFromName(names[c->face], NULL, &family);
        GdipCreateFont(family, part(c->size, 0), 0, 2, &font);
        format = new_format(c->typographic, 0x1000);
        GdipSetStringFormatHotkeyPrefix(format, 1);
        GdipSetStringFormatAlign(format, c->align);
        GdipSetStringFormatTrimming(format, 0);
        blank(0xffffffffu);
        GdipSetTextRenderingHint(graphics, c->hint);
        GdipDrawString(graphics, text[c->text], -1, font, at, format, brush);
        say("d ");
        say_dec(k);
        dump(0xffffffffu, c->hint == 5);
        GdipDeleteStringFormat(format);
        GdipDeleteFont(font);
        gp_flush();
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
