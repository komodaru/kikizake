#include "tx.h"
#include "mixfont.h"
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipCreateMatrix2(REAL a, REAL b, REAL c, REAL d, REAL e, REAL f, GPOBJ *m);
static REAL fr(int v,int d){DWORD e=127+31-d,m=(DWORD)v,s=0; if(!v)return 0; if(v<0){s=0x80000000u;m=(DWORD)-v;} while(!(m&0x80000000u)){m<<=1;e--;} return s|((e)<<23)|((m>>8)&0x7fffff);}
static GPOBJ g,fam; 
/* 幅の下の語で速い道かを見る: 高さ/大きさ。 full は 1.2451 なので、全角の字を混ぜた高さと比べる */
static int fast(int z,int d){GPOBJ font=NULL;REAL R[4]={0,0,0,0},b[4],c[4];int n,l;U16 s[3]={'a','b','c'};
 GdipCreateFont(fam,fr(z,d),0,2,&font);GdipMeasureString(g,s,3,font,R,NULL,b,&n,&l);s[1]=0x4e00;GdipMeasureString(g,s,3,font,R,NULL,c,&n,&l);GdipDeleteFont(font);return b[3]!=c[3];}
void entry(void){
 GPOBJ image,coll,m; DWORD token; int n,h,j;
 static const int SX[]={1,2,3,4,8,16,64,100,200,256,400,1024}; /* 分母 4 */
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,MIXFONT,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);
 for(h=0;h<12;h++)for(j=0;j<12;j++){int lo=0,hi=1<<17; GdipCreateMatrix2(fr(SX[h],2),0,0,fr(SX[j],2),0,0,&m);GdipSetWorldTransform(g,m);
  while(hi-lo>1){int k=(lo+hi)/2; if(fast(k,4))lo=k;else hi=k;}
  say_dec(SX[h]);say(" ");say_dec(SX[j]);say(" ");say_dec(lo);end_line();}
 { static const int T[]={0,1,2,3,4,6,8,10,12,14,16,18,20,22,24,26,28,30}; for(h=0;h<18;h++){GdipCreateMatrix2(fr(1,0),fr(1,T[h]),0,fr(1,0),0,0,&m);GdipSetWorldTransform(g,m);say("s ");say_dec(T[h]);say(" ");say_dec(fast(320,4));GdipCreateMatrix2(fr(1,0),0,fr(1,T[h]),fr(1,0),0,0,&m);GdipSetWorldTransform(g,m);say(" ");say_dec(fast(320,4));end_line();} }
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
