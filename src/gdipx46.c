#include "gdiplus.h"
#include "gdipshow.h"
#include "drawfont.h"
static unsigned char file[sizeof DRAWFONT+64]; static unsigned char hold[60][sizeof DRAWFONT+64];
void entry(void){
  static const U16*const T[]={u"FF",u"GG",u"FG",u"GF"};
  static const DWORD INK[]={0xff000000,0x80000000,0xff808080};
  REAL at[4]={0x41200000,0x41200000,0,0};
  DWORD token=show_start(); GPOBJ ty=new_format(TRUE,NO_CLIP|NO_WRAP); int i,j,h,k; (void)file;
  for(i=1;i<60;i++){ unsigned char*m; GPOBJ f; DWORD n;
    for(n=0;n<sizeof DRAWFONT;n++) hold[i][n]=((const unsigned char*)DRAWFONT)[n];
    m=table(hold[i],"post"); m[12]=0;m[13]=0;m[14]=0;m[15]=1; m=table(hold[i],"hmtx"); for(k=0;k<16;k++) if(m+4*k<hold[i]+sizeof DRAWFONT && m[4*k]==8 && m[4*k+1]==0) put_short(m+4*k,21*i+5);
    f=new_font(family_of(hold[i],sizeof DRAWFONT),part(64,0));
    for(k=0;k<1;k++){ GPOBJ b; GdipCreateSolidFill(INK[k],&b); black=b;
    for(j=0;j<4;j++)for(h=5;h<6;h++) one(k==0?"over":k==1?"half":"gray",i,j,T[j],f,at,ty,h);} }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
