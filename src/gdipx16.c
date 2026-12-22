#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "zeds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 960
#define H 40
static DWORD px[H][W];static GPOBJ fam,image,graphics,brush;


void entry(void){DWORD token;int k,z,i,n,x,y;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();GPOBJ fams[2];
 static const int Z[]={14,16,17,20};
 fams[0]=family_of(ZV0,sizeof ZV0);fams[1]=family_of(ZV1,sizeof ZV1);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 for(k=0;k<2;k++)for(z=0;z<4;z++){GPOBJ fmt=new_format(1,0x4000|0x1000),font=NULL;GdipCreateFont(fams[k],part(Z[z],0),0,2,&font);
  for(i=0;i<52;i++){say_dec(0);say(" ");say_dec(k);say(" ");say_dec(Z[z]*4);say(" ");say_dec(i);
   for(n=26;n<62;n+=2){REAL r[4]={part(10,0),0,0,0};U16 s[64];int a=-1,b=-1;for(x=0;x<n;x++)s[x]=(U16)(i<26?65+i:71+i);s[n]=0;
   for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
   GdipDrawString(graphics,s,-1,font,r,fmt,brush);
   y=Z[z]*4/5-Z[z]*4/13;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){if(a<0)a=x;b=x;}
   say(" ");say_dec(a);say(",");say_dec(b);}
  end_line();}}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
