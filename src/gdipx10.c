#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "evenq.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 1000
#define H 80
static DWORD px[H][W];static GPOBJ fam,image,graphics,brush;

void entry(void){int p,z,k,x,y;DWORD token;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 GPOBJ fams[4];fams[0]=family_of(EVEN0,sizeof EVEN0);fams[1]=family_of(EVEN1,sizeof EVEN1);fams[2]=family_of(EVEN2,sizeof EVEN2);fams[3]=family_of(EVEN3,sizeof EVEN3);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);
 for(k=0;k<4;k++)for(p=0;p<2;p++){say_dec(k);say(" ");say_dec(p);for(z=2;z<450;z++){
  GPOBJ fmt=new_format(1,p?0x4000|0x1000|0x40000000:0x4000|0x1000),font=NULL;REAL r[4]={part(10,0),0,0,0};int a=-1,b=-1;
  r[1]=part(40-z*4/5,0);
  GdipCreateFont(fams[k],part(z*2+1,1),0,2,&font);for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
  GdipSetTextRenderingHint(graphics,1);GdipDrawString(graphics,u"xx",-1,font,r,fmt,brush);
  for(y=0;y<H&&b<0;y++)for(x=0,a=-1,b=-1;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){if(a<0)a=x;else b=x;}
  say(" ");if(b<0)say("?");else say_dec(b-a);GdipDeleteFont(font);}
  end_line();}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
