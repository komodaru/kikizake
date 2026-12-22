#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "teds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 160
#define H 24
static DWORD px[H][W];static GPOBJ image,graphics,brush,fmt;
static int at[20],cnt;
static void go(GPOBJ font,const U16*s){REAL r[4]={part(10,0),0,0,0};int x,y=11;for(x=0;x<W;x++)px[y][x]=0xffffffff;
 GdipDrawString(graphics,s,-1,font,r,fmt,brush);cnt=0;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)&&cnt<20)at[cnt++]=x;}
static unsigned char copies[98][sizeof TV];
void entry(void){DWORD token;DWORD i,x;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
GPOBJ font=NULL;
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 fmt=new_format(1,0x5000);
 for(i=0;i<98;i++){unsigned char*b=copies[i];for(x=0;x<sizeof TV;x++)b[x]=TV[x];
  if(i<97){b[HMTX+4*i]=3;b[HMTX+4*i+1]=0xe8;} if(i==0){b[HMTX]=4;b[HMTX+1]=0x2c;}
  GdipCreateFont(family_of(b,sizeof TV),part(20,0),0,2,&font);go(font,i==34?u"BBBBBBBB\u3042":u"AAAAAAAA\u3042");say("f ");say_dec(i);for(x=0;x<(DWORD)cnt;x++){say(" ");say_dec(at[x]);}end_line();}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
