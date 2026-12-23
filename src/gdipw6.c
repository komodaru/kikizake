#define BODY canvas(ARGB,WHITE);GdipSetTextRenderingHint(graphics,0);GdipDrawString(graphics,u"a",-1,NULL,a,pl,black);D(2,1);D(4,0);
#include "gdiplus.h"
#include "gdipshow.h"
static GPOBJ pg,pl; static REAL a[4]={0x41200000,0x41200000,0,0}; static GPOBJ f24;
IMPORT DWORD WINAPI GdipMeasureString(GPOBJ g, const U16 *t, int n, GPOBJ f, const REAL *r, GPOBJ fmt, REAL *box, int *c, int *l);
static void m(DWORD n,const U16*t,int h){REAL b[4]={0,0,0,0};int c,l;DWORD s;canvas(ARGB,WHITE);GdipSetTextRenderingHint(graphics,h);s=GdipMeasureString(graphics,t,-1,f24,a,pl,b,&c,&l);say("m ");say_dec(n);say(" ");say_dec(h);say(" ");say_dec(s);say(" ");say_hex(b[2]);end_line();}
#define D(n,h) one("d",n,0,u"Ag\u6f22",f24,a,pl,h)
static void fresh(void){GPOBJ im;GdipCreateBitmapFromScan0(WIDTH,HEIGHT,WIDTH*4,ARGB,(PIXEL_BYTE*)pixels,&im);GdipGetImageGraphicsContext(im,&graphics);GdipSetPageUnit(graphics,PIXELS);}
void entry(void){
  DWORD token=show_start(); pg=named(u"MS PGothic");pl=new_format(FALSE,0); f24=new_font(pg,part(24,0));
  BODY
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
