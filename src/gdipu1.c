#include "gdiplus.h"
#include "gdipshow.h"
/* rows of the text rectangle where whole-width line drawn: print picture runs of a text of spaces/letters with style */
static void rows(void){int x,y; for(y=0;y<HEIGHT;y++){int l=-1,r=-1;DWORD v=0,m=0;for(x=0;x<WIDTH;x++) if(pixels[y][x]!=WHITE){if(l<0){l=x;v=pixels[y][x];}r=x;} if(l>=0){ for(x=l;x<=r;x++) if(pixels[y][x]!=v)m++; say(" ");say_dec(y);say(":");say_dec(l);say("-");say_dec(r+1);say("/");say_hex(v);say("/");say_hex(pixels[y][(l+r)/2]);say("/");say_hex(pixels[y][r]); } } end_line();}
static void go(const char*n,GPOBJ fam,int s16,int style,const U16*t,GPOBJ f,int h,DWORD fx,DWORD fy){GPOBJ font=NULL;REAL a[4]={part(160+fx,4),part(160+fy,4),0,0};DWORD st;
 GdipCreateFont(fam,part(s16,4),style,PIXELS,&font); canvas(ARGB,WHITE);GdipSetTextRenderingHint(graphics,h);st=GdipDrawString(graphics,t,-1,font,a,f,black);
 say(n);say(" ");say_dec(s16);say(" ");say_dec(style);say(" ");say_dec(h);say(" ");say_dec(fx);say(" ");say_dec(fy);say(" =");say_dec(st);rows();GdipDeleteFont(font);}
void entry(void){ out=GetStdHandle(STD_OUTPUT_HANDLE); DWORD token=show_start(); GPOBJ g=named(u"MS Gothic"),p=named(u"MS PGothic"),pl=new_format(FALSE,0),ty=new_format(TRUE,NO_CLIP|NO_WRAP); int s,h,i,k;
 for(s=9;s<=64;s++) for(k=4;k<=8;k+=4){ go("nb",g,s*16,k,u"\u00a0\u00a0\u00a0",ty,1,0,0); go("nb",g,s*16,k,u"\u00a0\u00a0\u00a0",ty,4,0,0);}
 for(h=1;h<6;h++) for(i=0;i<16;i+=3) for(k=4;k<=12;k+=4){ go("fr",g,24*16,k,u"\u00a0\u00a0\u00a0",ty,h,i,0); go("fr",g,24*16,k,u"\u00a0\u00a0\u00a0",pl,h,0,i); go("fr2",p,24*16+i,k,u"\u00a0a\u00a0",ty,h,0,0);}
 for(h=1;h<6;h++){ go("sp",g,384,4,u"  a  ",pl,h,0,0); go("ja",p,384,4,u"\u3042 a",pl,h,0,0); go("ja",p,384,4,u"\u3042\n a",pl,h,0,0); go("ab",p,384,4,u"ab",ty,h,0,0);go("ab",p,384,0,u"ab",ty,h,0,0);}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);}
