#include "tx.h"
#include "allfont.h"
static const U16 T[]={0x61,0x31,0x4e00,0x3042,0x3041,0x3001,0x300c,0x23,0xa1,0x3002,0x21,0x25,0x2d,0x22,0x24,0x28,0x2002,0x2024,0x2027,0x3000,0x2c,0x2e,0x2f,0x3a,0x29,0xa0,0x2014,0x2019,0xac00};
#define NT (sizeof T/sizeof T[0])
void entry(void){
 static const REAL W[4]={0,0,0x42080000,0x41800000},V[4]={0,0,0x41d00000,0x41800000},X[4]={0,0,0x42280000,0x41800000}; /* 4・3・5 字と少し */
 GPOBJ image,g,coll,fam=NULL,q,t,font=NULL; DWORD token; int n; unsigned c,y; 
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,ALLFONT,sizeof ALLFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);GdipCreateFont(fam,0x41800000,0,2,&font);
 GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);GdipSetStringFormatTrimming(q,0);
 for(c=LO;c<HI;c++){char o[4*NT+4];char*p=o;
  for(y=0;y<NT;y++){U16 s[6]={'z',' ','a',(U16)c,T[y]};REAL b[4];int k=15,l=0;GdipMeasureString(g,s,5,font,W,q,b,&k,&l);*p++=(char)('0'+k);}
  *p++=' ';
  for(y=0;y<NT;y++){U16 s[6]={'z',' ','a',(U16)c,' ',T[y]};REAL b[4];int k=15,l=0;GdipMeasureString(g,s,6,font,X,q,b,&k,&l);*p++=(char)('0'+k);}
  *p++=' ';
  for(y=0;y<NT;y++){U16 s[6]={'z',' ',T[y],(U16)c};REAL b[4];int k=15,l=0;GdipMeasureString(g,s,4,font,V,q,b,&k,&l);*p++=(char)('0'+k);}
  *p++=' ';
  for(y=0;y<NT;y++){U16 s[6]={'z',' ',T[y],' ',(U16)c};REAL b[4];int k=15,l=0;GdipMeasureString(g,s,5,font,W,q,b,&k,&l);*p++=(char)('0'+k);}
  *p=0;say(o);end_line();}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
