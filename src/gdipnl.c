#include "gdiplus.h"
#include "gdiptext.h"
#include "nlfont.h"
void entry(void){
 static const REAL F[4]={0,0,0,0}; GPOBJ image,g,font=NULL,q,fam; DWORD token; int i;
 static const char*const N[]={"MS Gothic","MS PGothic","Arial"};
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 fam=family_of(NLFONT,sizeof NLFONT);GdipCreateFont(fam,0x45000000,0,2,&font); q=new_format(TRUE,0x4804);
 say("lf ");say_measured(g,u"\u4e00\n",2,font,F,q);say("crlf ");say_measured(g,u"\u4e00\r\n",3,font,F,q);say("cr ");say_measured(g,u"\u4e00\r",2,font,F,q);say("one ");say_measured(g,u"\u4e00",1,font,F,q);say("hy ");say_measured(g,u"\u4e00\u2011",2,font,F,q);say("tab ");say_measured(g,u"\u4e00\t",2,font,F,q);
 for(i=0;i<3;i++){U16 w[40];int k=0;for(;N[i][k];k++)w[k]=(U16)N[i][k];w[k]=0;GdipCreateFontFamilyFromName(w,NULL,&fam);GdipCreateFont(fam,0x45000000,0,2,&font);say(N[i]);say(" ");say_measured(g,u"a\n",2,font,F,q);say_measured(g,u"a\u00b6",2,font,F,q);say_measured(g,u"a",1,font,F,q);}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
