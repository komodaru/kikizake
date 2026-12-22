#include "gdiplus.h"
#include "gdipshow.h"
#include "stripfont.h"
#define FONTS 60
static unsigned char hold[FONTS][sizeof STRIPFONT];
static DWORD wide[24][700];
void entry(void){
  REAL at[4]={0x41200000,0,0,0};
  DWORD token=show_start(); GPOBJ ty=new_format(TRUE,NO_CLIP|NO_WRAP),im,gr; int i,k,s,x; DWORD seed=12345;
  gr=strip_canvas(wide[0],700,24,&im);
  for(i=0;i<FONTS;i++){ unsigned char*m; GPOBJ fam; DWORD n; int adv,ink;
    seed=seed*1103515245u+12345u; adv=700+(int)((seed>>16)%600); seed=seed*1103515245u+12345u; ink=(i%3==0)?adv-120+(int)((seed>>16)%240):40+(int)((seed>>16)%(DWORD)(adv-60));
    for(n=0;n<sizeof STRIPFONT;n++) hold[i][n]=((const unsigned char*)STRIPFONT)[n];
    m=table(hold[i],"hmtx"); put_short(m+8,adv);
    m=table(hold[i],"glyf"); for(k=0;k<200;k++) if(m[k]==0&&m[k+1]==100){put_short(m+k,ink);k++;} else if(m[k]==0xff&&m[k+1]==0x9c){put_short(m+k,-ink);k++;}
    m=table(hold[i],"name"); for(k=0;k<256;k++) if(m[k]==0&&m[k+1]=='0'&&m[k+2]==0&&m[k+3]=='0'){m[k+3]=(unsigned char)('0'+i%10);m[k+1]=(unsigned char)('0'+i/10);}
    fam=family_of(hold[i],sizeof STRIPFONT);
    for(s=9;s<34;s++){ GPOBJ f=NULL; int l=-1,last=0; DWORD was=WHITE; GdipCreateFont(fam,part(s,0),0,PIXELS,&f);
      for(x=0;x<700*24;x++) wide[0][x]=WHITE;
      GdipSetTextRenderingHint(gr,1); GdipDrawString(gr,u"LLLLLLLLLLLL",-1,f,at,ty,black);
      for(k=0;k<24;k++){for(x=0;x<700;x++) if(wide[k][x]!=WHITE){ if(l<x)l=x; } } for(k=0;k<24;k++) if(wide[k][l>=0?l:0]!=WHITE)break;
      say("tl ");say_dec(adv);say(" ");say_dec(ink);say(" ");say_dec(s);say("=");
      if(k<24) for(x=0;x<700;x++){ if(wide[k][x]!=was){say(" ");say_dec(x);} was=wide[k][x]; } (void)last; end_line(); GdipDeleteFont(f);} }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
