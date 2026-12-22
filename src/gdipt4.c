#include "tx.h"
#include "vfont.h"
void entry(void){
 static const REAL R[4]={0,0,0,0}; static const U16 T[]={'A','B',0x2606};
 GPOBJ image,g,coll,fam=NULL,q,font=NULL; DWORD token; int i,n; 
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image); GdipStringFormatGetGenericTypographic(&q);
 for(i=0;i<(int)(sizeof VF/sizeof VF[0]);i++){
 GdipNewPrivateFontCollection(&coll);say_dec(i);say(" ");say_status(GdipPrivateAddMemoryFont(coll,VF[i].p,VF[i].n));GdipGetFontCollectionFamilyList(coll,1,&fam,&n);say_status(GdipCreateFont(fam,0x41800000,0,2,&font));say(" ");
 measure(g,T,1,font,R,q,0);measure(g,T,2,font,R,q,0);measure(g,T,3,font,R,q,0);}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
