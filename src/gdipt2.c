#include "tx.h"
static const U16 S0[]={'A'},S1[]={'A','B'},S2[]={'A',' ','B'},S3[]={'A','B',' ',' '},S4[]={0x3042,0x3042,'C'},S5[]={'1','a','b','D','E','0'},S6[]={' '},S7[]={'A','\n','B','C'},S8[]={'A','\r','\n','\n','B','\n'},S9[]={0x4e00,'z',0xff6b},S10[]={'A','B','\n'},S11[]={'A','B','&','C'},S12[]={'\t','A'},S13[]={'A','-','B'};
static const struct{const U16*s;int n;} S[]={{S0,1},{S1,2},{S2,3},{S3,4},{S4,3},{S5,6},{S6,1},{S7,4},{S8,6},{S9,3},{S10,3},{S11,4},{S12,2},{S13,3}};
static const REAL Z[]={0x41000000,0x41280000,0x41400000,0x4155eb85,0x41800000,0x41a00000,0x42053333,0x42c80000};
static const U16 WRAP[]={'A','B',' ','C','D',' ',' ',0x3042,0x3042,' ','a','-','b','b','b','b','b','b','E',' ','A'};
static const DWORD FL[]={0,1,2,4,0x20,0x400,0x800,0x1000,0x2000,0x4000,0x6004,0x3000,0x5000};
static REAL fi(int v){ /* v/2 を float に */ DWORD e=127+30,m=(DWORD)v; if(!v)return 0; while(!(m&0x80000000u)){m<<=1;e--;} return ((e)<<23)|((m>>8)&0x7fffff);}
void entry(void){
 static const REAL R[4]={0,0,0,0}; GPOBJ image,g,fam[2],fmt[3],f,font=NULL; DWORD token; int a,z,m,s,i,w;
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 fam[0]=kz_family(); fam[1]=named("MS Gothic");
 GdipStringFormatGetGenericDefault(&fmt[0]); GdipStringFormatGetGenericTypographic(&fmt[1]); fmt[2]=NULL;
 for(a=0;a<2;a++)for(z=0;z<8;z++){GdipCreateFont(fam[a],Z[z],0,2,&font);
  for(m=0;m<3;m++)for(s=0;s<14;s++){say("a ");say_dec(a);say(" ");say_dec(z);say(" ");say_dec(m);say(" ");say_dec(s);say(" =");measure(g,S[s].s,S[s].n,font,R,fmt[m],0);}
 }
 /* 幅 */
 for(a=0;a<2;a++){GdipCreateFont(fam[a],Z[4],0,2,&font);
  for(m=0;m<13;m++){GPOBJ q;GdipCreateStringFormat((int)FL[m],0,&q);
   for(w=1;w<520;w+=(w<60?1:7)){REAL r[4]={0,0,0,0};r[2]=fi(w);
    say("w ");say_dec(a);say(" ");say_hex(FL[m]);say(" ");say_dec(w);say(" =");measure(g,WRAP,21,font,r,q,0);}
  }}
 gp_flush();
 GdipCreateFont(fam[1],Z[4],0,2,&font);
 for(i=1;i<0x10000;i++){U16 t[2];REAL b[4]={0,0,0,0};int c=0,l=0;t[0]='A';t[1]=(U16)i;say_status(GdipMeasureString(g,t,2,font,R,NULL,b,&c,&l));say_words(b+2,2);say(" ");say_dec(c);say(" ");say_dec(l);end_line();}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
