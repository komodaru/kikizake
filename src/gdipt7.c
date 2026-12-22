#include "tx.h"
#include "allfont.h"
static const U16 T[]={0x61,0x31,0x4e00,0x3042,0x3041,0x3001,0x300c,0x23,0x483,0x600,0x7eb,0xa1,0x6f0,0x305,0xe00,0x3002,0x21,0x300,0xfe00,0x25,0x363,0x2d,0x22,0x24,0x30,0x9f2,0x28,0xe3f,0x2002,0x2024,0x2027,0x20,0x3000,0x2c,0x2e,0x2f,0x3a,0x29,0x41,0xa0,0x2014,0x2019,0x26,0x1,0xac00};
#define NT (sizeof T/sizeof T[0])
void entry(void){
 static const REAL W[4]={0,0,0x42080000,0x41800000}; /* 34 (4 字と少し) */
 GPOBJ image,g,coll,fam=NULL,q,t,font=NULL; DWORD token; int n; unsigned p,x,y; 
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,ALLFONT,sizeof ALLFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);GdipCreateFont(fam,0x41800000,0,2,&font);
 GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);GdipSetStringFormatTrimming(q,0);
 for(p=0;p<NT;p++)for(x=0;x<NT;x++){char o[NT+1];for(y=0;y<NT;y++){U16 s[5];REAL b[4];int c=15,l=0;s[0]='z';s[1]=' ';s[2]=T[p];s[3]=T[x];s[4]=T[y];GdipMeasureString(g,s,5,font,W,q,b,&c,&l);o[y]=(char)('0'+c);}o[NT]=0;say(o);end_line();}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
