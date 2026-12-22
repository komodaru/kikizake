#include "tx.h"
#include "widefnt.h"
static GPOBJ g,font,q; 
static void run(DWORD fl,const U16 *pre){ int c,n,l; DWORD last=1,lastn=99; int from=0; REAL R[4]={0,0,0,0},b[4];
 GPOBJ t; GdipStringFormatGetGenericTypographic(&t);GdipCloneStringFormat(t,&q);GdipSetStringFormatFlags(q,fl);
 say("run ");say_dec(fl);say("\r\n");
 for(c=1;c<0x10000;c++){U16 s[3];s[0]=0x4e00;s[1]=(U16)c;s[2]=0x4e00; if(c>=0xd800&&c<0xe000)continue; n=l=-1;b[2]=0;GdipMeasureString(g,s,3,font,R,q,b,&n,&l);
  if(b[2]!=last||(DWORD)(n*16+l)!=lastn){last=b[2];lastn=(DWORD)(n*16+l);say_dec((DWORD)c);say(" ");say_hex(last);say(" ");say_dec(lastn);say("\r\n");}}
 }
void entry(void){ GPOBJ image,coll,fam=NULL;DWORD token;int n;
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,WIDEFNT,sizeof WIDEFNT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);
 GdipCreateFont(fam,0x45000000,0,2,&font);
 run(0x40005004,0); 
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
