#define BODY D(1,1);f24=new_font(named(u"MS Gothic"),part(24,0));D(2,0);D(3,5);f24=new_font(named(u"MS Gothic"),part(40,0));D(4,0);D(5,5);
#include "gdiplus.h"
#include "gdipshow.h"
static GPOBJ pg,pl; static REAL a[4]={0x41200000,0x41200000,0,0}; static GPOBJ f24;
#define D(n,h) one("d",n,0,u"Ag\u6f22",f24,a,pl,h)
static void fresh(void){GPOBJ im;GdipCreateBitmapFromScan0(WIDTH,HEIGHT,WIDTH*4,ARGB,(PIXEL_BYTE*)pixels,&im);GdipGetImageGraphicsContext(im,&graphics);GdipSetPageUnit(graphics,PIXELS);}
void entry(void){
  DWORD token=show_start(); pg=named(u"MS PGothic");pl=new_format(FALSE,0); f24=new_font(pg,part(24,0));
  BODY
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
