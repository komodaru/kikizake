#include "tx.h"
#include "mixfont.h"
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipCreateMatrix2(REAL a, REAL b, REAL c, REAL d, REAL e, REAL f, GPOBJ *m);
IMPORT DWORD WINAPI GdipResetWorldTransform(GPOBJ g);
IMPORT DWORD WINAPI GdipSetPageUnit(GPOBJ g, int u);
static REAL fi(int v){DWORD e=127+30,m=(DWORD)v,s=0; if(!v)return 0; if(v<0){s=0x80000000u;m=(DWORD)-v;} while(!(m&0x80000000u)){m<<=1;e--;} return s|((e)<<23)|((m>>8)&0x7fffff);}
static U16 S[4096];
void entry(void){
 GPOBJ image,g,coll,fam=NULL,q=NULL,font=NULL,m; DWORD token; int n,k,h,i;REAL R[4]={0,0,0,0};
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,MIXFONT,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);
 for(i=0;i<4096;i++)S[i]=u"abc"[i%3];
 for(k=350;k<2200;k++){ GdipCreateFont(fam,fi(k*2),0,2,&font);say("Z ");say_dec(k);say(" =");measure(g,S,3,font,R,q,0);GdipDeleteFont(font);}
 for(k=1;k<4096;k+=k<300?1:37){ GdipCreateFont(fam,fi(20),0,2,&font);say("L ");say_dec(k);say(" =");measure(g,S,k,font,R,q,0);GdipDeleteFont(font);}
 {static const int M[][4]={{1,0,0,1},{2,0,0,2},{4,0,0,1},{1,0,0,4},{2,1,0,2},{2,0,1,2},{0,2,-2,0},{-2,0,0,2},{2,0,0,-2},{-2,0,0,-2},{2,2,-2,2},{100,0,0,100},{200,0,0,200},{400,0,0,400},{1,0,0,400},{400,0,0,1},{0,0,0,2},{2,0,0,0}};
 for(h=0;h<18;h++)for(i=0;i<2;i++){GdipCreateMatrix2(fi(M[h][0]),fi(M[h][1]),fi(M[h][2]),fi(M[h][3]),0,0,&m);GdipSetWorldTransform(g,m);GdipCreateFont(fam,fi(20),0,i?3:2,&font);
  say("M ");say_dec(h);say(" ");say_dec(i);say(" =");measure(g,S,3,font,R,q,0);S[1]=0x4e00;measure(g,S,3,font,R,q,0);S[1]='b';}
 GdipResetWorldTransform(g);
 for(h=0;h<7;h++)for(i=0;i<7;i++){GdipSetPageUnit(g,h);font=NULL;GdipCreateFont(fam,fi(20),0,i,&font);if(!font)continue;say("U ");say_dec(h);say(" ");say_dec(i);say(" =");measure(g,S,3,font,R,q,0);S[1]=0x4e00;measure(g,S,3,font,R,q,0);S[1]='b';}}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
