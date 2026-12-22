#include "tx.h"
#include "allfont.h"
static REAL fi(int v){DWORD e=127+30,m=(DWORD)v; if(!v)return 0; while(!(m&0x80000000u)){m<<=1;e--;} return ((e)<<23)|((m>>8)&0x7fffff);}
static int N(const U16*s){int n=0;while(s[n])n++;return n;}
static const U16 T0[]=u"z \u4e00\u3042\u4e00\u3001\u300c\u4e00\u4e00\u300d\u4e00",T1[]=u"\u4e00\u3042\u4e00\u3001\u300c\u4e00\u4e00\u300d\u4e00",T2[]=u"aaa-bbb,ccc/ddd eee",T3[]=u"ab\u4e00\u4e00cd\u4e00ef",T4[]=u"aaaaaaaaaa bb",T5[]=u"a  \u4e00 \u3001\u3001b";
static const U16*const T[]={T0,T1,T2,T3,T4,T5};
void entry(void){
 GPOBJ image,g,coll,fam[2],q[3],font=NULL; DWORD token; int i,n,w,a,m; 
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,ALLFONT,sizeof ALLFONT);GdipGetFontCollectionFamilyList(coll,1,&fam[0],&n); fam[1]=named("MS Gothic");
 GdipCreateStringFormat(0x6004,0,&q[0]); GdipCreateStringFormat(0x4000,0,&q[1]);GdipCreateStringFormat(0x4000,0x411,&q[2]);
 for(a=0;a<2;a++){GdipCreateFont(fam[a],0x41800000,0,2,&font);
 for(m=0;m<3;m++)for(i=0;i<6;i++)for(w=1;w<12;w++){REAL R[4]={0,0,0,0};R[2]=fi(w*16+4);say_dec(a);say(" ");say_dec(m);say(" ");say_dec(i);say(" ");say_dec(w);say(" =");measure(g,T[i],N(T[i]),font,R,q[m],1);}}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
