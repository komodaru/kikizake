#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "ueds.h"
#include "uall.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 160
#define H 24
static DWORD px[H][W];static GPOBJ image,graphics,brush,fmt;
static int at[20],cnt;
static void go(GPOBJ font,const U16*s){REAL r[4]={part(10,0),0,0,0};int x,y=11;for(x=0;x<W;x++)px[y][x]=0xffffffff;
 GdipDrawString(graphics,s,-1,font,r,fmt,brush);cnt=0;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)&&cnt<20)at[cnt++]=x;}
void entry(void){DWORD token;DWORD i,x,a,last=0xffffffff,first=0;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
GPOBJ font=NULL;
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 fmt=new_format(1,0x5000);
 GdipCreateFont(family_of(UALL,sizeof UALL),part(20,0),0,2,&font);
 {static const U16 AN[]={0x41,0x370,0x402,0x391,0x531,0x10a0,0x1681,0x16a0,0x1f00,0x2002,0x2003,0x2009,0x2013,0xa000,0xe001,0xfb13,0xff9e,0x451,0x587,0x3ac,0x30a2,0xff21,0x6f22,0x5d0};static const U16 RG[][2]={{0x370,0x590},{0x10a0,0x1100},{0x1680,0x1700},{0x1f00,0x2060},{0xa000,0xa4d0},{0xe000,0xe010},{0xf8f0,0xf900},{0xfb00,0xfb20},{0xff90,0xffa4}};static const int SOLO[]={10,20,31,41,52,62,73,83,93,104,114,125};
 {DWORD g;for(g=0;g<9;g++){last=0xffffffff;for(i=RG[g][0];i<RG[g][1];i++){DWORD m=0;
  for(a=0;a<24;a++){U16 s[14];int k,same;for(k=0;k<12;k++)s[k]=k>=4&&k<8?i:AN[a];s[12]=0x3042;s[13]=0;go(font,s);same=cnt==13;for(k=0;k<cnt&&k<12;k++)same&=at[k]==SOLO[k];m|=same<<a;}
  if(m!=last){if(last!=0xffffffff){say_hex(first);say(" ");say_hex(last);end_line();}first=i;last=m;}}
 say_hex(first);say(" ");say_hex(last);end_line();}}
 {static const U16 ONES[]={0xa0,0x2002,0x2003,0x2009,0x2013,0xff9e,0x20,0x41,0x2014,0x3000};int q;for(a=0;a<10;a++)for(q=0;q<3;q++){U16 s[14];int k;for(k=0;k<12;k++)s[k]=k>=4&&k<8&&(q||k==5)?ONES[a]:q==2?0x3042:0x41;s[12]=0x3042;s[13]=0;go(font,s);say("one ");say_hex(ONES[a]);say(" ");say_dec(q);for(k=0;k<cnt;k++){say(" ");say_dec(at[k]);}end_line();}}}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
