#include "tx.h"
static const U16 S0[]={'A'},S1[]={'A','B'},S2[]={'A',' ','B'},S3[]={'A','B',' ',' '},S4[]={0x3042,0x3042,'C'},S5[]={'1','a','b','D','E','0'},S6[]={' '},S7[]={'A','\n','B','C'},S8[]={'A','\r','\n','\n','B','\n'},S9[]={0x4e00,'z',0xff6b};
static const struct{const U16*s;int n;} S[]={{S0,1},{S1,2},{S2,3},{S3,4},{S4,3},{S5,6},{S6,1},{S7,4},{S8,6},{S9,3}};
/* 8, 10.5, 12, 13.37, 16, 20, 33.3, 100 */
static const REAL Z[]={0x41000000,0x41280000,0x41400000,0x4155eb85,0x41800000,0x41a00000,0x42053333,0x42c80000};
void entry(void){
 static const REAL R[4]={0,0,0,0}; GPOBJ image,g,fam[2],fmt[2],f; DWORD token; int a,z,h,m,s;
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 fam[0]=kz_family(); fam[1]=named("MS Gothic");
 GdipStringFormatGetGenericDefault(&f); GdipCloneStringFormat(f,&fmt[0]); GdipStringFormatGetGenericTypographic(&f); GdipCloneStringFormat(f,&fmt[1]);
 for(a=0;a<2;a++)for(z=0;z<8;z++){GPOBJ font=NULL; GdipCreateFont(fam[a],Z[z],0,2,&font);
  for(h=0;h<6;h++){GdipSetTextRenderingHint(g,h);for(m=0;m<2;m++)for(s=0;s<10;s++){say_dec(a);say(" ");say_dec(z);say(" ");say_dec(h);say(" ");say_dec(m);say(" ");say_dec(s);say(" =");measure(g,S[s].s,S[s].n,font,R,fmt[m],1);}}
  gp_flush();}
 GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
