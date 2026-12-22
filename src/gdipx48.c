#include "gdiplus.h"
#include "gdipshow.h"
#include "drawfont.h"
static unsigned char hold[sizeof DRAWFONT+64];
void entry(void){
  static const DWORD INK[]={0xff000000,0xffffffff,0xff2060a0,0x80ffffff,0x40ff8020};
  static const DWORD BACK[]={0x80204060,0x40ff8020,0xc0ff3000,0x10ffffff,0xfe808080};
  REAL at[4]={0x41200000,0x41200000,0,0}; DWORD n;
  DWORD token=show_start(); GPOBJ ty=new_format(TRUE,NO_CLIP|NO_WRAP); int i,j; GPOBJ f;
  for(n=0;n<sizeof DRAWFONT;n++) hold[n]=((const unsigned char*)DRAWFONT)[n];
  f=new_font(family_of(hold,sizeof DRAWFONT),part(64,0));
  for(i=0;i<5;i++){ GPOBJ b; GdipCreateSolidFill(INK[i],&b);
    for(j=0;j<5;j++){ DWORD st; canvas(ARGB,BACK[j]); GdipSetTextRenderingHint(graphics,5);
      st=GdipDrawString(graphics,u"G",-1,f,at,ty,b); say("mix "); say_dec(i); say(" "); say_dec(j); tell(st,BACK[j]); } }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
