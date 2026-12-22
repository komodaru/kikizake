#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
IMPORT DWORD WINAPI GdipSetTextContrast(GPOBJ graphics, DWORD value);
#define W 160
#define H 96
static DWORD px[H][W];
static GPOBJ image, graphics, brush;
static void two(DWORD v){static const char D[]="0123456789abcdef";char t[3];t[0]=D[v>>4&15];t[1]=D[v&15];t[2]=0;say(t);}
static void blank(DWORD c){int x,y;for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=c;}
/* 白と違う画素の範囲と中身 */
static void dump(DWORD back,int color){
  int x,y,x0=W,x1=-1,y0=H,y1=-1;
  for(y=0;y<H;y++)for(x=0;x<W;x++)if(px[y][x]!=back){if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y;}
  if(x1<0){say(" none");end_line();return;}
  say(" ");say_dec(x0);say(" ");say_dec(y0);say(" ");say_dec(x1+1);say(" ");say_dec(y1+1);end_line();
  for(y=y0;y<=y1;y++){for(x=x0;x<=x1;x++){DWORD p=px[y][x];if(color==2){say(" ");two(p>>24);two(p>>16);two(p>>8);two(p);}else if(color){say(" ");two(p>>16);two(p>>8);two(p);}
     else if((p&255)==(p>>8&255)&&(p&255)==(p>>16&255))two(255-(p&255));else say("!!");}
   end_line();}
}
static void open_canvas(DWORD format){GdipCreateBitmapFromScan0(W,H,W*4,format,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);}
