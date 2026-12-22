#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "weds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 640
#define H 40
static DWORD px[H][W];static GPOBJ image,graphics,brush;
static void run(const char*tag,GPOBJ font,GPOBJ fmt,const U16*s,int sixteenths){REAL r[4]={part(sixteenths,4),part(10,0),0,0};int x,y;
 for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
 GdipDrawString(graphics,s,-1,font,r,fmt,brush);
 say(tag);say_dec((DWORD)sixteenths);say(":");y=22;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){say(" ");say_dec((DWORD)x);}
 end_line();}
void entry(void){DWORD token;int f,i,n,c,x;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();GPOBJ fam,fmt[2],font=NULL;
 fam=family_of(XV0,sizeof XV0);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 fmt[0]=new_format(0,0x5000);fmt[1]=new_format(1,0x5000);GdipCreateFont(fam,part(20,0),0,2,&font);
 for(f=0;f<2;f++)for(i=0;i<26;i++)for(n=1;n<12;n++){U16 s[16];c=0;s[c++]=0x3042;for(x=0;x<n;x++)s[c++]=65+i;s[c++]=0x3042;s[c]=0;say_dec(f);say(" ");say_dec(i);say(" ");say_dec(n);say(" ");run("",font,fmt[f],s,160);}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
