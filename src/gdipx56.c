#include "gdiplus.h"
#include "gdipshow.h"
IMPORT BOOL WINAPI SystemParametersInfoA(UINT action, UINT param, void *value, UINT flags);
void entry(void){
  DWORD token=show_start(); GPOBJ pg=named(u"MS PGothic"),g=named(u"MS Gothic"),pl=new_format(FALSE,0); DWORD m,h,s,v,k; REAL a[4]={0x41200000,0x41200000,0,0};
  for(m=0;m<4;m++){ if(m){ SystemParametersInfoA(0x4b,m>1,NULL,0); if(m>1)SystemParametersInfoA(0x200b,0,(void*)(m-1),0);} 
   SystemParametersInfoA(0x4a,0,&v,0);SystemParametersInfoA(0x200a,0,&k,0); say("set ");say_dec(v);say(" ");say_dec(k);end_line();
   { GPOBJ im; GdipCreateBitmapFromScan0(WIDTH,HEIGHT,WIDTH*4,ARGB,(PIXEL_BYTE*)pixels,&im); GdipGetImageGraphicsContext(im,&graphics); GdipSetPageUnit(graphics,PIXELS);}
   for(s=16;s<=32;s+=8) for(h=0;h<6;h++){ one("mono",m,s,u"Ag\u6f22",new_font(g,part(s,0)),a,pl,h); one("prop",m,s,u"Ag\u6f22",new_font(pg,part(s,0)),a,pl,h);} }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
