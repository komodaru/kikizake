/*
 * GDI+ の行の、命令の決めた送り幅の字の並び。
 *
 * 命令の決めた幅の和と、測った幅の和が違うとき、空白と字の間をどう詰めて広げるかを、字の棒の位置から書く。
 * 一行は: 測り方、文章の番号、書体の大きさ、空白の幅、字の幅、棒の画素の列。
 */
#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdipdraw.h"
#include "stripfont.h"

#define WIDTH 2200
#define HEIGHT 48
#define SPACES 3
#define LETTERS 3

static const int SPACE[SPACES] = {180, 522, 1230};
static const int LETTER[LETTERS] = {974, 1010, 1074};
static const int SIZE[] = {15, 17, 20};
/* 折り返す行の幅。 */
#define ROOM 200
/* 測り方の数。 */
#define WAYS 6
/* 空白でない字の終わりの行・区切りの中の空白・文字の種類の区切り・改行しない空白・タブ。 */
static const U16 *const TEXT[] = {
    u"LLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLL",
    u"LLLLLLLL LLLLLLLLL LLLLLLL",
    u"LLLLLLLLLLLLLLLLLLLL LLLLLLLLLLLLLLLLLLLL LLLLLLLLLLLLLLLLLLLL L",
    u" LLLLL L LLLLLLLLLLLLLLLLLL  LLLLLLLLLLLLLLLLLL  ",
    u"LLLLLLLLLLLLLLLLLLLL\u3042LLLLLLLLLLLLLLLLLLLLLLLLL\u3042",
    u"\u3042LLLLLLLLLL LLLLLLLLLLLLLLLL LLLLLLL\u3042",
    u"LLLLLLLLLLLLLLL\u6f22\u5b57\u30ab\u30ca\u304b\u306a\u3001LLLLLLLLLLLLLLL LLLLLLLLLLLL\u3042",
    u"LLLLLLLL \u3042\u3042\u3042 LLLLLLLLLLLLLL\u3000LLLLLLLLLLLLLL  \u6f22",
    u"LLLLLLLLLLLLLL\u00a0LLLLLLLLLLLLLL\u00a0\u00a0LLLLLLLLLLLLLLLLLL \u00a0LL",
    u"LLLLLLLLLLLLLLLLLLLL LLLLL\tLLLLLLLLLLLLLLLLLLLLL\t",
};

static DWORD pixels[HEIGHT][WIDTH];
static unsigned char files[60][sizeof STRIPFONT];

/* 空白の幅が `space`、英字の大文字の幅が `letter` の、`index` 番目の書体。 */
static GPOBJ strips(int index, int space, int letter) {
    unsigned char *file = files[index];
    unsigned char *at;
    DWORD i;
    for (i = 0; i < sizeof STRIPFONT; i++) {
        file[i] = STRIPFONT[i];
    }
    at = table(file, "hmtx");
    put_short(at + 4, space);
    put_short(at + 8, letter);
    /* 名前の終わりの 00 を、書体の番号に変える。 */
    at = table(file, "name");
    for (i = 0; i < 256; i++) {
        if (at[i] == 0 && at[i + 1] == '0' && at[i + 2] == 0 && at[i + 3] == '0') {
            at[i + 3] = (unsigned char)('0' + index % 10); at[i + 1] = (unsigned char)('0' + index / 10);
        }
    }
    return family_of(file, sizeof STRIPFONT);
}


void entry(void) {
    static const int EM[]={10,13,16,19,22,25,28,31,34,37};
    static const int SP[]={40,90,140,190,240,290,340,390};
    DWORD token; GPOBJ image; GPOBJ graphics; GPOBJ black=NULL; GPOBJ format; int e,p,n,k,i,x;
    out = GetStdHandle(STD_OUTPUT_HANDLE); token = gp_start();
    graphics = strip_canvas(pixels[0], WIDTH, HEIGHT, &image); GdipCreateSolidFill(BLACK, &black);
    format = new_format(TRUE, NO_WRAP | NO_CLIP);
    for (p=0;p<8;p++) for(e=0;e<10;e++) {
        /* letter width with fraction .4 px */
        int l=(int)(((EM[e]/2*100+40)*2048)/(EM[e]*100)); GPOBJ font=NULL;
        if (e%5==0) {}
        { static int made; GPOBJ fam; if (made>=60) continue; (void)fam; }
        { static GPOBJ fams[8][10]; static unsigned char f2[80][sizeof STRIPFONT]; unsigned char*file=f2[p*10+e];unsigned char*at;
          for(i=0;i<(int)sizeof STRIPFONT;i++)file[i]=STRIPFONT[i]; at=table(file,"hmtx");put_short(at+4,SP[p]);put_short(at+8,l);at=table(file,"name");
          for(i=0;i<256;i++)if(at[i]==0&&at[i+1]=='0'&&at[i+2]==0&&at[i+3]=='0'){at[i+1]=(unsigned char)('0'+p);at[i+3]=(unsigned char)('0'+e);}
          fams[p][e]=family_of(file,sizeof STRIPFONT); GdipCreateFont(fams[p][e],part(EM[e],0),0,PIXELS,&font);}
        for(k=1;k<4;k++) for(n=0;n<4;n++){ static U16 s[200]; int m=0,tot=(EM[e]+1+n*k*2/3)*5/2+3,q; const REAL AT[4]={0x41200000,0,0,0}; DWORD last=WHITE; 
          for(q=0;q<tot;q++){ s[m++]='L'; if(q%(tot/(k+1)+1)==tot/(k+1)) s[m++]=' '; } s[m]=0;
          GdipDrawString(graphics,s,-1,font,AT,format,black);
          say_dec(SP[p]);say(" ");say_dec(EM[e]);say(" ");say_dec(l);say(" ");for(q=0;q<m;q++)say(s[q]==' '?"s":"L");say(":");
          for(x=0;x<WIDTH;x++){DWORD v=WHITE;int yy;for(yy=0;yy<HEIGHT;yy++)if(pixels[yy][x]!=WHITE)v=BLACK; if(v!=last){last=v; if(v!=WHITE){say(" ");say_dec(x);}} }
          for(x=0;x<WIDTH*HEIGHT;x++)pixels[0][x]=WHITE;
          end_line(); }
        GdipDeleteFont(font);
    }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
