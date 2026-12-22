#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "placefont.h"
#include "evenq.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 1000
#define H 80
static DWORD px[H][W];static GPOBJ fam,image,graphics,brush;

static void go(const char*n,GPOBJ f,const U16*s,int y0,int slope,int hint,DWORD fl){int z,x,y;say(n);
 for(z=2;z<50;z++){GPOBJ fmt=new_format(1,0x4000|0x1000|fl),font=NULL;REAL r[4]={part(10,0),0,0,0};int k=0;
  r[1]=part(y0-(slope?z*4/5:0),0);
  GdipCreateFont(f,part(z*2+1,1),0,2,&font);for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
  GdipSetTextRenderingHint(graphics,hint);GdipDrawString(graphics,s,-1,font,r,fmt,brush);
  for(y=0;y<H;y++){for(x=0;x<W;x++)if(px[y][x]!=0xffffffff)break;if(x<W)break;}
  y+=z/8;say(" ");for(x=0;x<W&&y<H;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){if(k++)say(",");say_dec(x);}
  GdipDeleteFont(font);}
 end_line();}
void entry(void){DWORD token;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 GPOBJ e=family_of(EVEN0,sizeof EVEN0);fam=family_of(PLACEFONT,sizeof PLACEFONT);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);
 go("place-abcdfa",fam,u"abcdfa",20,0,1,0);go("place-aa",fam,u"aa",20,0,1,0);go("place-aa-slope",fam,u"aa",40,1,1,0);go("place-abcdfa-slope",fam,u"abcdfa",40,1,1,0);
 go("place-aaaaaaaaaa",fam,u"aaaaaaaaaa",20,0,1,0);go("even-xx",e,u"xx",20,0,1,0);go("even-xxxxx",e,u"xxxxx",20,0,1,0);go("place-h3",fam,u"abcdfa",20,0,3,0);go("place-h2",fam,u"abcdfa",20,0,2,0);
 go("place-laid",fam,u"abcdfa",20,0,1,0x40000000);go("place-abcdfa",fam,u"abcdfa",20,0,1,0);
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
