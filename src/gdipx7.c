#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "placefont.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 1000
#define H 80
static DWORD px[H][W];static GPOBJ fam,image,graphics,brush;
static void run(int p,int t,int z,const U16*s,int x16,int h){
  GPOBJ fmt=new_format(t,p?0x4000|0x1000|0x40000000:0x4000|0x1000),font=NULL;REAL r[4]={part(x16,4),part(20,0),0,0};int x,y,k;
  GdipCreateFont(fam,part(z,4),0,2,&font);for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
  GdipSetTextRenderingHint(graphics,h);GdipDrawString(graphics,s,-1,font,r,fmt,brush);
  say_dec(p);say(" ");say_dec(t);say(" ");say_dec(z);say(" ");say_dec(x16);say(" ");say_dec(h);say(" ");
  for(k=0;s[k];k++){char c[2]={s[k]==' '?'_':(char)s[k],0};say(c);}
  for(y=0;y<H;y++){for(x=0;x<W;x++)if(px[y][x]!=0xffffffff)break;if(x<W)break;}
  y+=3;for(x=0;x<W&&y<H;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){say(" ");say_dec(x);}
  end_line();GdipDeleteFont(font);}
void entry(void){int p,z,i,j,n;DWORD token;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 static const int Z[]={15*16+8,16*16,15*16+15,21*16+8};static const char*const F[]={"ff","cc","fc","cf"};
 fam=family_of(PLACEFONT,sizeof PLACEFONT);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);
 for(p=0;p<2;p++)for(z=0;z<4;z++)for(i=0;i<4;i++)for(n=10;n<56;n++){U16 s[61];for(j=0;j<n-1;j++)s[j]=(U16)F[i][0];s[n-1]=(U16)F[i][1];s[n]=0;run(p,1,Z[z],s,160,1);}
 for(p=0;p<2;p++)for(i=0;i<4;i++)for(n=20;n<30;n++){U16 s[61];for(j=0;j<n;j++)s[j]='f';s[n]=0;run(p,1,256,s,160+4*i,1);}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
