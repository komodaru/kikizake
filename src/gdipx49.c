#include "gdiplus.h"
#include "gdipshow.h"
void entry(void){
  static const U16*const T[]={u"\u3042\u30a2\uff71\u6f22",u"\uff71\u6f22",u"\u3042\uff71\uff71\u6f22",u"\u3042\uff71"};
  REAL at[4]={0x41200000,0x41200000,0,0};
  DWORD token=show_start(); GPOBJ pg=named(u"MS PGothic"),pl=new_format(FALSE,0); int s,t,x,y;
  for(s=9*16;s<40*16;s+=s<24*16?1:5){ GPOBJ f=new_font(pg,part(s,4));
    for(t=0;t<4;t++){ int was=0; canvas(ARGB,WHITE); GdipSetTextRenderingHint(graphics,1); GdipDrawString(graphics,T[t],-1,f,at,pl,black);
      say("sz ");say_dec(s);say(" ");say_dec(t);say("=");
      for(x=0;x<WIDTH;x++){int l=0;for(y=0;y<HEIGHT;y++)l|=pixels[y][x]!=WHITE; if(l!=was){say(" ");say_dec(x);} was=l;} end_line(); }
    GdipDeleteFont(f); }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
