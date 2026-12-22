#include "gdiplus.h"
#include "gdipshow.h"
#include "stripfont.h"
#define FONTS 40
static unsigned char hold[FONTS][sizeof STRIPFONT];
void entry(void){
  REAL at[4]={0x41200000,0x41200000,0,0};
  DWORD token=show_start(); GPOBJ pl=new_format(FALSE,ALWAYS_LAID|NO_CLIP); int i,k,s,x,h;
  for(i=0;i<FONTS;i++){ unsigned char*m; GPOBJ fam; DWORD n; int adv=700+i*13;
    for(n=0;n<sizeof STRIPFONT;n++) hold[i][n]=((const unsigned char*)STRIPFONT)[n];
    m=table(hold[i],"hmtx"); put_short(m+8,adv);
    m=table(hold[i],"glyf"); for(k=0;k<200;k++) if(m[k]==0&&m[k+1]==100){put_short(m+k,400);k++;} else if(m[k]==0xff&&m[k+1]==0x9c){put_short(m+k,-400);k++;}
    m=table(hold[i],"name"); for(k=0;k<256;k++) if(m[k]==0&&m[k+1]=='0'&&m[k+2]==0&&m[k+3]=='0'){m[k+3]=(unsigned char)('0'+i%10);m[k+1]=(unsigned char)('0'+i/10);}
    fam=family_of(hold[i],sizeof STRIPFONT);
    for(s=9;s<64;s++){ GPOBJ f=NULL; GdipCreateFont(fam,part(s,0),0,PIXELS,&f);
      say("st ");say_dec(adv);say(" ");say_dec(s);say("=");
      for(h=1;h<6;h+=2){ int a=-1,b=-1,w=0; canvas(ARGB,WHITE); GdipSetTextRenderingHint(graphics,h); GdipDrawString(graphics,u"LL",-1,f,at,pl,black);
        for(x=0;x<WIDTH;x++){int y,l=0;for(y=0;y<HEIGHT;y++)l|=pixels[y][x]!=WHITE; if(l&&!w){if(a<0)a=x;else if(b<0)b=x;} w=l;}
        say(" ");say_dec(b-a); }
      end_line(); GdipDeleteFont(f);} }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
