#include "gdiplus.h"
#include "gdipshow.h"
void entry(void){
  static const U16*const T[]={u"Wab FF",u"\u3042\u30a2\uff71 a\u6f22b",u"iiii"};
  REAL at[4]={0x41200000,0x41200000,0,0};
  DWORD token=show_start(); GPOBJ pg=named(u"MS PGothic"),go=named(u"MS Gothic"),pl=new_format(FALSE,0),ty=new_format(TRUE,NO_CLIP|NO_WRAP); int s,t,h,g;
  for(s=17;s<128;s+=2) for(g=0;g<2;g++){ GPOBJ f=new_font(g?go:pg,part(s,1));
    for(t=0;t<3;t++) for(h=1;h<6;h++) one(g?"m":"p",s,t,T[t],f,at,t==2?ty:pl,h);
    GdipDeleteFont(f); }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
