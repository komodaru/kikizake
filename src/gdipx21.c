#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "ueds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 160
#define H 24
static DWORD px[H][W];static GPOBJ image,graphics,brush,fmt;
static int at[20],cnt;
static void go(GPOBJ font,const U16*s){REAL r[4]={part(10,0),0,0,0};int x,y=11;for(x=0;x<W;x++)px[y][x]=0xffffffff;
 GdipDrawString(graphics,s,-1,font,r,fmt,brush);cnt=0;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)&&cnt<20)at[cnt++]=x;}
void entry(void){DWORD token;DWORD i,x,a,last=0xffffffff,first=0;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 GPOBJ fam[10],font=NULL;
#define F(i) fam[i]=family_of(UV##i,sizeof UV##i);
 F(0)F(1)F(2)F(3)F(4)F(5)F(6)F(7)F(8)F(9)
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 fmt=new_format(1,0x5000);
 for(i=0;i<10;i++){GdipCreateFont(fam[i],part(20,0),0,2,&font);go(font,u"AAAAAAAA\u3042");say("f ");say_dec(i);for(x=0;x<(DWORD)cnt;x++){say(" ");say_dec(at[x]);}end_line();}
 GdipCreateFont(fam[0],part(20,0),0,2,&font);
 {static const U16 AN[]={0x41,0x3042,0x30a2,0x6f22,0xff21,0x3005,0x2014,0xac00,0x3000};static const int SOLO[]={10,20,31,41,52,62,73,83,93,104,114,125};
 for(i=1;i<0xffff;i++){DWORD m=0;if(i>=0xd7ff&&i<=0xe000)continue;
  for(a=0;a<9;a++){U16 s[13];int k,same;for(k=0;k<12;k++)s[k]=k>=4&&k<8?i:AN[a];s[12]=0;go(font,s);same=cnt==12;for(k=0;k<cnt&&k<12;k++)same&=at[k]==SOLO[k];m|=same<<a;}
  if(m!=last){if(last!=0xffffffff){say_hex(first);say(" ");say_hex(last);end_line();}first=i;last=m;}}
 say_hex(first);say(" ");say_hex(last);end_line();}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
