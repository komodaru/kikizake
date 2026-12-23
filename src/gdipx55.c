#include "gdiplus.h"
#include "gdipshow.h"
#include "drawfont.h"
void entry(void){
  DWORD token=show_start(); GPOBJ pg=named(u"MS PGothic"),ty=new_format(TRUE,NO_CLIP|NO_WRAP),pl=new_format(FALSE,0); int i,h,s; 
  for(s=0;s<3;s++){ GPOBJ f=s<2?new_font(pg,part(s?49:24,s)):new_font(family_of(DRAWFONT,sizeof DRAWFONT),part(64,0));
   for(i=0;i<32;i++){ REAL a[4]={0,0,0,0}; 
    for(h=1;h<6;h++){ a[0]=part(320,5);a[1]=part(320+i,5); one("y",i,s*3,u"FG",f,a,ty,h); if(s<2)one("y",i,s*3+1,u"\u3042 g",f,a,pl,h);
     a[1]=part(320,5);a[0]=part(320+i,5); one("x",i,s*3,u"FG",f,a,ty,h); if(s<2)one("x",i,s*3+1,u"\u3042 g",f,a,pl,h);} } }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
