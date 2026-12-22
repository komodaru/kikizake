#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "seds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 720
#define H 24
static DWORD px[H][W];static GPOBJ image,graphics,brush,fmt;
static int at[70],cnt;
static void go(GPOBJ font,const U16*s){REAL r[4]={part(10,0),0,0,0};int x,y=11;for(x=0;x<W;x++)px[y][x]=0xffffffff;
 GdipDrawString(graphics,s,-1,font,r,fmt,brush);cnt=0;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)&&cnt<70)at[cnt++]=x;}
void entry(void){DWORD token;DWORD i,x,a;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
GPOBJ font=NULL;
 static const char*const P[]={"LLsLL","LLLLLsLLLLL","LsLLLsLLLLsL","LLLLLLLLsLLLLLLLLLsLLLLLLL","sLLLLL","LLLLLs","LLLLLss","LLLssLLL","LLLLLLLLLLLLsLLLLLLLLLLLLLLsLLLLLLLLLLLLLLsLLLLLLLLLLLL","LLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLL"};
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 fmt=new_format(1,0x5000);GdipCreateFont(family_of(SV,sizeof SV),part(20,0),0,2,&font);
 for(a=0;a<3;a++)for(x=0;x<10;x++)for(i=0;i<26;i++){U16 s[70];int n=0,k;if(a<2)s[n++]=0x3042;for(k=0;P[x][k];k++)s[n++]=P[x][k]=='s'?32:65+i;if(a==0)s[n++]=0x3042;s[n]=0;go(font,s);
  say_dec(a);say(" ");say(P[x]);say(" ");say_dec(i);say(":");for(k=0;k<cnt;k++){say(" ");say_dec(at[k]);}end_line();}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
