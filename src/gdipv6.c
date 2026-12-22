#include "tx.h"
#include "mixfont.h"
IMPORT DWORD WINAPI GdipSetStringFormatTabStops(GPOBJ f, REAL first, int n, const REAL *t);
static REAL fi(int v){DWORD e=127+31,m=(DWORD)v; DWORD sg=0; if(!v)return 0; if(v<0){sg=0x80000000u;m=(DWORD)-v;} while(!(m&0x80000000u)){m<<=1;e--;} return sg|((e)<<23)|((m>>8)&0x7fffff);}
static DWORD rs=61; static DWORD rnd(DWORD n){rs=rs*1103515245u+12345u;return (rs>>16)%n;}
static const U16 AL[]=u"a1\u4e00\u3041\u3001\u300c!%-\"$\u2002\u2024,/\u00a0\u2014 \u3000W";
void entry(void){
 GPOBJ image,g,coll,fam=NULL,q,t,font=NULL; DWORD token; int i,n,k; 
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,MIXFONT,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);
 GdipCreateFont(fam,fi(2048),0,2,&font);
 for(k=0;k<3000;k++){U16 s[24];REAL R[4],T[4],first=0;int nt=0,ts[4]={0,0,0,0};int len=1+(int)rnd(14),ty=(int)rnd(2),al=0,la=0,tr=0,hk=0,w=0,h=0;DWORD fl=0x5000;
  for(i=0;i<len;i++)s[i]=AL[rnd(sizeof AL/2-1)];
  fl=rnd(4)?0x4000:0x5800;if(rnd(6)==0)fl=0x4800;tr=(int)rnd(5);if(fl&0x800)tr=0;h=rnd(3)?0:1+(int)rnd(9000);w=1+(int)rnd(rnd(3)?16000:5000);al=(int)rnd(3);
  if(ty){GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);fl|=4;GdipSetStringFormatFlags(q,fl);}else GdipCreateStringFormat((int)fl,0,&q);
  if(nt){for(i=0;i<nt;i++)T[i]=fi(ts[i+1]);first=fi(ts[0]);GdipSetStringFormatTabStops(q,first,nt,T);}
  GdipSetStringFormatAlign(q,al);GdipSetStringFormatLineAlign(q,la);GdipSetStringFormatTrimming(q,tr);GdipSetStringFormatHotkeyPrefix(q,hk);
  R[0]=0;R[1]=0;R[2]=fi(w);R[3]=fi(h);
  { int c[14]={k,ty,al,la,tr,hk,w,h,nt,ts[0],ts[1],ts[2],ts[3],(int)fl}; for(i=0;i<14;i++){if(c[i]<0){say("-");c[i]=-c[i];}say_dec((DWORD)c[i]);say(" ");} for(i=0;i<len;i++){say(" ");say_dec(s[i]);}say(" =");}
  measure(g,s,len,font,R,q,1); GdipDeleteStringFormat(q);}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
