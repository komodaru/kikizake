#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "varw.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 1000
#define H 80
static DWORD px[H][W];static GPOBJ fam,image,graphics,brush;

void entry(void){DWORD token;int q,i,x,y;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 static const int Q[]={205,235,275,305,415,485,475,425,215,155,125,105,145,480,490};
 fam=family_of(VARW,sizeof VARW);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);
 for(q=0;q<15;q++){GPOBJ fmt=new_format(1,0x4000|0x1000),font=NULL;say_dec(Q[q]);GdipCreateFont(fam,part(Q[q]/5,1),0,2,&font);
  for(i=0;i<52;i++){REAL r[4]={part(10,0),0,0,0};U16 s[3];int a=-1,b=-1;s[0]=s[1]=(U16)(i<26?65+i:71+i);s[2]=0;
   for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
   GdipSetTextRenderingHint(graphics,1);GdipDrawString(graphics,s,-1,font,r,fmt,brush);
   for(y=0;y<H&&b<0;y++)for(x=0,a=-1,b=-1;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){if(a<0)a=x;else b=x;}
   say(" ");say_dec(b-a);}
  end_line();}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
