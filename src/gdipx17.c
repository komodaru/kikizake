#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "yeds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 960
#define H 40
static DWORD px[H][W];static GPOBJ fam,image,graphics,brush;


void entry(void){DWORD token;int k,i,n,x,y,c=0;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();GPOBJ fams[16];
#define X(i) fams[c++]=family_of(YV##i,sizeof YV##i);
 FONTS(X)
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 for(k=0;k<c;k++){GPOBJ fmt=new_format(1,0x4000|0x1000),font=NULL;GdipCreateFont(fams[k],part(EM[k],0),0,2,&font);
  for(i=0;i<52;i++){say_dec(k);say(" ");say_dec(i);
   for(n=33;n<53;n+=5){REAL r[4]={part(10,0),0,0,0};U16 s[64];int b=-1;for(x=0;x<n;x++)s[x]=(U16)(i<26?65+i:71+i);s[n]=0;
   for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
   GdipDrawString(graphics,s,-1,font,r,fmt,brush);
   y=EM[k]*4/5-EM[k]*4/13;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff))b=x;
   say(" ");say_dec(b);}
  end_line();}}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
