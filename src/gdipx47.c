#include "gdiplus.h"
#include "gdipshow.h"
#include "drawfont.h"
static unsigned char file[sizeof DRAWFONT+64]; static unsigned char hold[40][sizeof DRAWFONT+64];
void entry(void){
  static const int EM[]={64,60,50,45,33};
  REAL at[4]={0x42a00000,0x41200000,0,0};
  DWORD token=show_start(); GPOBJ ty=new_format(TRUE,NO_CLIP|NO_WRAP); int i,e,k,x,y; (void)file;
  for(i=0;i<40;i++){ unsigned char*m; GPOBJ fam; DWORD n; int adv=32+i*17+(i>30?(i-30)*40:0);
    for(n=0;n<sizeof DRAWFONT;n++) hold[i][n]=((const unsigned char*)DRAWFONT)[n];
    m=table(hold[i],"hmtx"); for(k=0;k<16;k++) if(m+4*k<hold[i]+sizeof DRAWFONT && m[4*k]==8 && m[4*k+1]==0) put_short(m+4*k,adv);
    fam=family_of(hold[i],sizeof DRAWFONT);
    for(e=0;e<5;e++){ GPOBJ f=new_font(fam,part(EM[e],0)); int l=WIDTH,r=0,g=0,run=0;
      canvas(ARGB,WHITE); GdipSetTextRenderingHint(graphics,1); GdipDrawString(graphics,u"FF",-1,f,at,ty,black);
      say("adv ");say_dec(adv);say(" ");say_dec(EM[e]);
      for(y=0;y<HEIGHT;y++)for(x=0;x<WIDTH;x++)if(pixels[y][x]!=WHITE&&(x==0||pixels[y][x-1]==WHITE)){say(" ");say_dec(x);}
      say("="); for(y=0;y<HEIGHT;y++)for(x=0;x<WIDTH;x++)if(pixels[y][x]!=WHITE){l=x<l?x:l;r=x>=r?x+1:r;} say_dec(l);say(" ");say_dec(r);end_line(); (void)g;(void)run;
      GdipDeleteFont(f);} }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
