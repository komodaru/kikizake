#include "tx.h"
#include "allfont.h"
static const U16 REP[]={'a','1','(',')','-','$','%',',','.','!','?','/','"','\'',':',0xa0,0x4e00,0x3042,0x3041,0x30fc,0x3001,0x300c,0x300d,0x2014,0x2026,0xff21,0xff71,0xac00,'\t',0x200b,'+','&'};
#define NR (sizeof REP/sizeof REP[0])
static char hx(int v){return (char)(v<10?'0'+v:'a'+v-10);}
void entry(void){
 static const REAL R[4]={0,0,0,0}; static const REAL W[4]={0,0,0x41d00000,0x41800000}; /* 26 (3 字と少し), 16 */
 GPOBJ image,g,coll,fam=NULL,q,font=NULL; DWORD token; int i,n,k; 
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);say_status(GdipPrivateAddMemoryFont(coll,ALLFONT,sizeof ALLFONT));GdipGetFontCollectionFamilyList(coll,1,&fam,&n);say_status(GdipCreateFont(fam,0x41800000,0,2,&font));end_line();
 {GPOBJ t;GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);}GdipSetStringFormatTrimming(q,0);
 for(i=1;i<0x10000;i++){U16 t[4];REAL b[4]={0,0,0,0};int c=0,l=0;char o[2*NR+3];
  t[0]='A';t[1]=(U16)i;say_status(GdipMeasureString(g,t,2,font,R,NULL,b,&c,&l));say_words(b+2,2);say_dec(c);say_dec(l);say(" ");
  t[0]='z';t[1]=' ';
  for(k=0;k<(int)NR;k++){c=15;t[2]=(U16)i;t[3]=REP[k];GdipMeasureString(g,t,4,font,W,q,b,&c,&l);o[k]=hx(c);}
  o[NR]=' ';
  for(k=0;k<(int)NR;k++){c=15;t[2]=REP[k];t[3]=(U16)i;GdipMeasureString(g,t,4,font,W,q,b,&c,&l);o[NR+1+k]=hx(c);}
  o[2*NR+1]=0;say(o);end_line();}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
