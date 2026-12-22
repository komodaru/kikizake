#include "gdiplus.h"
#include "gdipshow.h"
#include "drawfont.h"
static void edge(const char*n,int k,GPOBJ font,GPOBJ fmt,int hint,int x,int y,int w,int h){
  REAL at[4]; int l=WIDTH,r=0,p=HEIGHT,b=0,i,j;
  at[0]=part(x,8);at[1]=part(y,8);at[2]=part(w,8);at[3]=part(h,8);
  canvas(ARGB,WHITE);GdipSetTextRenderingHint(graphics,hint);GdipDrawString(graphics,u"\u2588\u2588\u2588\u2588",-1,font,at,fmt,black);
  for(j=0;j<HEIGHT;j++)for(i=0;i<WIDTH;i++)if(pixels[j][i]!=WHITE){l=i<l?i:l;r=i>=r?i+1:r;p=j<p?j:p;b=j+1;}
  say("edge ");say(n);say(" ");say_dec(k);say(" ");say_dec(hint);say("=");say_dec(l);say(" ");say_dec(p);say(" ");say_dec(r);say(" ");say_dec(b);end_line();
}
void entry(void){
  static const int SZ[]={10,14,18,22,26,30,42,54,11,25};
  static const U16*const T[]={u"\u6f22\u9451\u5370",u"Agj%&",u"\u3042\u306e\u308c\uff71",u"\u7dda\u8a9e\u9b31"};
  REAL at[4]={0x41200000,0x41200000,0,0};
  DWORD token=show_start(); GPOBJ go=named(u"MS Gothic"),nw=new_format(TRUE,NO_WRAP),ty=new_format(TRUE,NO_CLIP|NO_WRAP); int i,j,h;
  for(i=0;i<10;i++){GPOBJ f=new_font(go,part(SZ[i],0));for(j=0;j<4;j++)one("bare",SZ[i],j,T[j],f,at,ty,2);}
  GdipSetStringFormatTrimming(nw,0);
  { GPOBJ f=new_font(go,part(40,0));
  for(h=1;h<6;h+=2)for(i=0;i<32;i++){ edge("y",i,f,nw,h,20*256,10*256+i,50*256,20*256); edge("w",i,f,nw,h,20*256,10*256,50*256+i,20*256); edge("h",i,f,nw,h,20*256,10*256,50*256,20*256+i);edge("x",i,f,nw,h,20*256+i,10*256,50*256,20*256); } }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
