#include "tx.h"
#include "mixfont.h"
static const DWORD V[]={0x80000000,0xbf800000,0x00000001,0x38d1b717,0x3dcccccd,0x7fc00000,0x7f800000,0xff800000,0x4f000000,0x60000000,0x41900000,0x42000000,0x49742400,0x4c000000};
void entry(void){
 GPOBJ image,g,font=NULL,coll,fam=NULL,q; DWORD token; int i,k,n,tr;
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,MIXFONT,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);GdipCreateFont(fam,0x41a00000,0,2,&font);
 for(tr=0;tr<6;tr++)for(i=0;i<14;i++)for(k=0;k<8;k++){REAL r[4]={0,0,k&4?V[i]:0x42200000,k&4?0x42480000:V[i]};GdipCreateStringFormat((k&2?0x2000:0)|0x4000,0,&q);GdipSetStringFormatTrimming(q,tr);
  if(k&4){GdipSetStringFormatAlign(q,1+(k>>1&1));}
  say_dec((DWORD)tr);say(" ");say_dec((DWORD)i);say(" ");say_dec((DWORD)k);say("=");measure(g,k&1?u"\u4e00\u3042a bc\u4e00":u"ab cc bcW",k&1?7:9,font,r,q,0);GdipDeleteStringFormat(q);}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
