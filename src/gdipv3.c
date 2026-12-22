#include "tx.h"
#include "mixfont.h"
typedef unsigned char U8;
IMPORT DWORD WINAPI GdipSetWorldTransform(GPOBJ g, GPOBJ m);
IMPORT DWORD WINAPI GdipCreateMatrix2(REAL a, REAL b, REAL c, REAL d, REAL e, REAL f, GPOBJ *m);
IMPORT DWORD WINAPI GdipDeleteMatrix(GPOBJ m);

/* v / 2^s */
static REAL fr(int v,int sh){DWORD e=127+31-(DWORD)sh,m=(DWORD)v,s=0; if(!v)return 0; if(v<0){s=0x80000000u;m=(DWORD)-v;} while(!(m&0x80000000u)){m<<=1;e--;} return s|((e)<<23)|((m>>8)&0x7fffff);}
static DWORD rs=4242; static DWORD rnd(DWORD n){rs=rs*1103515245u+12345u;return (rs>>16)%n;}
static U8 *table(U8 *f,const char *t){int i,n=f[4]*256+f[5];for(i=0;i<n;i++){U8*r=f+12+16*i;if(r[0]==(U8)t[0]&&r[1]==(U8)t[1]&&r[2]==(U8)t[2]&&r[3]==(U8)t[3])return f+((DWORD)r[8]<<24|(DWORD)r[9]<<16|(DWORD)r[10]<<8|r[11]);}return 0;}
static void put2(U8*p,int v){p[0]=(U8)(v>>8);p[1]=(U8)v;}
static const U16 AL[]=u"abcW1  \u4e00\u3042";
void entry(void){
 GPOBJ image,g,q,t,m; DWORD token; int f,k,n,i;
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 for(f=0;f<200;f++){ U8*b=VirtualAlloc(0,sizeof MIXFONT,0x3000,4),*h; GPOBJ coll,fam=NULL; int upm,asc,desc,gap,ng;
  for(i=0;i<(int)sizeof MIXFONT;i++)b[i]=MIXFONT[i];
  upm=rnd(3)==0?(int)(16u<<rnd(11)):16+(int)rnd(4000); asc=(int)rnd((DWORD)upm*3/2+1);desc=(int)rnd((DWORD)upm/2+1);gap=rnd(2)?0:(int)rnd((DWORD)upm/2+1); if(asc+desc==0)asc=1;
  put2(table(b,"head")+18,upm);h=table(b,"hhea");put2(h+4,asc);put2(h+6,-desc);put2(h+8,gap);h=table(b,"OS/2");put2(h+68,asc);put2(h+70,-desc);put2(h+72,gap);put2(h+74,asc);put2(h+76,desc);
  h=table(b,"maxp");ng=h[4]*256+h[5];h=table(b,"hmtx");for(i=0;i<ng;i++)put2(h+4*i,1+(int)rnd((DWORD)upm*2));
  GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,b,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);
  say("F ");say_dec(upm);say(" ");say_dec(asc);say(" ");say_dec(desc);say(" ");say_dec(gap);for(i=0;i<ng;i++){say(" ");say_dec(h[4*i]*256u+h[4*i+1]);}end_line();
  for(k=0;k<16;k++){ U16 s[12];int len=1+(int)rnd(8),ty=(int)rnd(2),al=(int)rnd(3),la=(int)rnd(3),pu=2,fu=2,x=0,sc=256; DWORD fl=rnd(2)?0x5000:0; REAL R[4],z; GPOBJ font=NULL;
   for(i=0;i<len;i++)s[i]=AL[rnd(rnd(2)?5:9)];
   if(rnd(4)==0){pu=(int)rnd(7);fu=(int)rnd(7);if(fu==1)fu=3;if(pu>=2&&rnd(2))sc=1+(int)rnd(1000);} if(rnd(4)==0)x=1+(int)rnd(3000);
   z=fr(1+(int)rnd(rnd(3)?6000:400),rnd(2)?4:6);
   R[0]=fr((int)rnd(2000)-1000,3);R[1]=fr((int)rnd(2000)-1000,3);R[2]=rnd(3)?fr((int)rnd(60000),5):0;R[3]=rnd(3)?fr((int)rnd(60000),5):0;
   GdipSetPageUnit(g,pu);if(pu>=2)GdipSetPageScale(g,fr(sc,8));else GdipSetPageScale(g,fr(1,0));
   GdipCreateMatrix2(x?fr(x,8):fr(1,0),0,0,x?fr(x,8):fr(1,0),0,0,&m);GdipSetWorldTransform(g,m);GdipDeleteMatrix(m);
   GdipCreateFont(fam,z,1,fu,&font);
   if(ty){GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);fl|=4;GdipSetStringFormatFlags(q,fl);}else GdipCreateStringFormat((int)fl,0,&q);
   GdipSetStringFormatAlign(q,al);GdipSetStringFormatLineAlign(q,la);GdipSetStringFormatTrimming(q,0);
   { int c[8]={ty,al,la,pu,sc,fu,x,(int)fl};for(i=0;i<8;i++){say_dec((DWORD)c[i]);say(" ");}say_words(&z,1);say_words(R,4);for(i=0;i<len;i++){say(" ");say_dec(s[i]);}say(" =");}
   measure(g,s,len,font,R,q,0); GdipDeleteStringFormat(q);GdipDeleteFont(font);}
 }
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
