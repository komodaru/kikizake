#include "tx.h"
#include "mixfont.h"
static REAL fi(int v){DWORD e=127+30,m=(DWORD)v; if(!v)return 0; while(!(m&0x80000000u)){m<<=1;e--;} return ((e)<<23)|((m>>8)&0x7fffff);}
void entry(void){
 GPOBJ image,g,coll,fam=NULL,q=NULL,font=NULL; DWORD token; int n,k,h;
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,MIXFONT,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);
 for(h=0;h<6;h++)for(k=1;k<700;k++){static const U16 s[]=u"abc";REAL R[4]={0,0,0,0};
  GdipSetTextRenderingHint(g,h);GdipCreateFont(fam,fi(k),0,2,&font);say_dec(h);say(" ");say_dec(k);say(" =");measure(g,s,3,font,R,q,0);GdipDeleteFont(font);}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
