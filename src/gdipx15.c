#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "stems.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 960
#define H 40
static DWORD px[H][W];static GPOBJ fam,image,graphics,brush;

void entry(void){DWORD token;int k,z,i,n,x,y,p;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();GPOBJ fams[4];
 fams[0]=family_of(SV0,sizeof SV0);fams[1]=family_of(SV1,sizeof SV1);fams[2]=family_of(SV2,sizeof SV2);fams[3]=family_of(SV3,sizeof SV3);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 for(p=0;p<2;p++)for(k=0;k<4;k++)for(z=8*4;z<34*4;z+=1+(z>80)){GPOBJ fmt=new_format(1,0x4000|0x1000|(p?0x40000000:0)),font=NULL;if(p&&z%4)continue;GdipCreateFont(fams[k],part(z,2),0,2,&font);
  for(i=0;i<6;i++){say_dec(p);say(" ");say_dec(k);say(" ");say_dec(z);say(" ");say_dec(i);
   for(n=26;n<62;n+=5){REAL r[4]={part(10,0),0,0,0};U16 s[64];int a=-1,b=-1;for(x=0;x<n;x++)s[x]=(U16)(97+i);s[n]=0;
   for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
   GdipDrawString(graphics,s,-1,font,r,fmt,brush);
   y=z/5-z/13;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){if(a<0)a=x;b=x;}
   say(" ");say_dec(a);say(",");say_dec(b);}
  end_line();}}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
