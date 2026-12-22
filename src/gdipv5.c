#include "tx.h"
void entry(void){
 GPOBJ image,g,font=NULL,coll,q,t; static GPOBJ F[600]; DWORD token; int i,k,n=0; static const U16 S[]=u"AVAToWa.fiflffi,Yo\"rn\"--/1/2\u3042\u30ab\u3099\u4e00\u3001\u300c\u300d\u30fc";REAL R0[4]={0,0,0,0},b[4];int c,l;U16 nm[40];
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);GdipNewInstalledFontCollection(&coll);GdipGetFontCollectionFamilyList(coll,600,F,&n);
 GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);GdipSetStringFormatFlags(q,0x40000004);
 for(i=0;i<n;i++){GdipGetFamilyName(F[i],nm,0);for(k=0;nm[k];k++){char x[2]={(char)nm[k],0};say(x);}say("=");GdipCreateFont(F[i],0x45000000,0,2,&font);if(!font){say("none");end_line();continue;}
  for(k=0;k<(int)(sizeof S/2)-1;k++){GdipMeasureString(g,S+k,1,font,R0,q,b,&c,&l);say_words(&b[2],1);}
  say(" |");for(k=0;k<(int)(sizeof S/2)-2;k++){GdipMeasureString(g,S+k,2,font,R0,q,b,&c,&l);say_words(&b[2],1);}
  end_line();GdipDeleteFont(font);font=NULL;}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
