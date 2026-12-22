#include "tx.h"
#include "mixfont.h"
static REAL fi(int v){DWORD e=127+30,m=(DWORD)v; if(!v)return 0; while(!(m&0x80000000u)){m<<=1;e--;} return ((e)<<23)|((m>>8)&0x7fffff);}
static DWORD rs=12345; static DWORD rnd(DWORD n){rs=rs*1103515245u+12345u;return (rs>>16)%n;}
static const U16 AL[]=u"abcA1 W  -,\u4e00\u4e8c\u3042\u3044\u3001\u300c\u300d\n\t&\r ";
static const DWORD FL[]={0,0,0x1000,0x4000,0x2000,0x800,4,0x5000,0x6000};
void entry(void){
 GPOBJ image,g,coll,fam=NULL,q,t,font=NULL; DWORD token; int i,n,k,r; 
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,MIXFONT,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);
 for(k=0;k<6000;k++){U16 s[16];REAL R[4];int len=1+(int)rnd(14),ty=(int)rnd(2),al=(int)rnd(3),la=(int)rnd(3),tr=(int)rnd(6),hk=(int)rnd(3),z=8+(int)rnd(20),w=(int)rnd(4)?(int)rnd(300):0,h=(int)rnd(3)?(int)rnd(160):0;DWORD fl=FL[rnd(9)],e=rnd(4)?22:5;
  if(k<2000){al=la=0;tr=0;hk=0;h=0;} else if(k<4000){tr=0;hk=0;}
  for(i=0;i<len;i++)s[i]=AL[rnd(e==5?11:e)];
  GdipCreateFont(fam,fi(z*2),0,2,&font); 
  if(ty){GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);fl|=4;GdipSetStringFormatFlags(q,fl);}else GdipCreateStringFormat((int)fl,0,&q);
  GdipSetStringFormatAlign(q,al);GdipSetStringFormatLineAlign(q,la);GdipSetStringFormatTrimming(q,tr);GdipSetStringFormatHotkeyPrefix(q,hk);
  R[0]=fi(6);R[1]=fi(10);R[2]=fi(w);R[3]=fi(h);
  { int c[9]={k,z,ty,al,la,tr,hk,w,h}; for(i=0;i<9;i++){say_dec(c[i]);say(" ");} say_dec(fl);for(i=0;i<len;i++){say(" ");say_dec(s[i]);}say(" =");}
  { REAL b[4]={UNSET,UNSET,UNSET,UNSET};int c=0,l=0; GdipMeasureString(g,s,len,font,R,q,b,&c,&l);say_words(b,4);say(" ");say_dec(c);say(" ");say_dec(l);say(" #");}
  measure(g,s,len,font,R,q,1); GdipDeleteStringFormat(q);GdipDeleteFont(font);}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
