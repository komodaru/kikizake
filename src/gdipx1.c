#include "gdipxd.h"
#include "drawfont.h"
static GPOBJ fam,fmt;
static void t(const char*n,int hint,const U16*s,int size4,int x16,int y16){
  REAL r[4]={part(x16,4),part(y16,4),0,0};GPOBJ font=NULL;DWORD st;
  GdipCreateFont(fam,part(size4,2),0,2,&font);
  blank(0xffffffff);GdipSetTextRenderingHint(graphics,hint);
  st=GdipDrawString(graphics,s,-1,font,r,fmt,brush);
  say(n);say(" h");say_dec(hint);say(" s");say_dec(size4);say(" x");say_dec(x16);say(" y");say_dec(y16);say(" =");say_dec(st);
  dump(0xffffffff,hint==0||hint==5);GdipDeleteFont(font);
}
void entry(void){int h,i;DWORD token;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 static const U16*const L[]={u"A",u"B",u"C",u"D",u"E"};static const char*const N[]={"A","B","C","D","E"};
 fam=family_of(DRAWFONT,sizeof DRAWFONT);fmt=new_format(TRUE,0x4000|0x1000);
 open_canvas(0x26200a);GdipCreateSolidFill(0xff000000,&brush);
 for(h=0;h<6;h++)for(i=0;i<5;i++){t(N[i],h,L[i],80,160,160);}
 for(h=1;h<6;h++)for(i=1;i<16;i++){t("A",h,L[0],80,160+i,160);t("A",h,L[0],80,160,160+i);}
 for(h=1;h<6;h++)for(i=81;i<88;i++)t("A",h,L[0],i,160,160);
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
