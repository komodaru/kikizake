#include "tx.h"
#include "mixfont.h"
#define NAN_ 0x7fc00000
#define INF_ 0x7f800000
IMPORT DWORD WINAPI GdipSetStringFormatDigitSubstitution(GPOBJ f, U16 l, int s);
static GPOBJ g,font;
static void m0(const char*nm,int a,int b2,const U16*s,int n,const REAL*r,GPOBJ q){REAL b[4]={UNSET,UNSET,UNSET,UNSET};int c=0x55,l=0x55;SetLastError(7);say(nm);say(" ");say_dec((DWORD)a);say(" ");say_dec((DWORD)b2);say("=");say_status(GdipMeasureString(g,s,n,font,r,q,b,&c,&l));say_words(b,4);say(" ");say_dec((DWORD)c);say(" ");say_dec((DWORD)l);end_line();}
void entry(void){
 GPOBJ image,coll,fam=NULL,q,t,keep; DWORD token; int i,j,k,n;REAL R0[4]={0,0,0,0},R1[4]={0x40400000,0x40a00000,0x42480000,0x42480000};REAL b[4];int c,l;
 static const U16 A[]=u"ab c ",B_[]=u"a\u4e00b c ";
 static const DWORD V[]={0x80000000,0xbf800000,0xc2c80000,0x3dcccccd,0x00000001,NAN_,INF_,0xff800000,0x4f000000,0x60000000};
 out=GetStdHandle(STD_OUTPUT_HANDLE); token=gp_start(); g=new_canvas(&image);
 GdipNewPrivateFontCollection(&coll);GdipPrivateAddMemoryFont(coll,MIXFONT,sizeof MIXFONT);GdipGetFontCollectionFamilyList(coll,1,&fam,&n);GdipCreateFont(fam,0x41a00000,0,2,&font);keep=font;
 m0("null s",0,0,NULL,3,R0,NULL);m0("null r",0,0,A,3,NULL,NULL);font=NULL;m0("null f",0,0,A,3,R0,NULL);font=keep;
 {GPOBJ h=g;g=NULL;m0("null g",0,0,A,3,R0,NULL);g=h;}
 say("null b=");c=l=0x55;say_status(GdipMeasureString(g,A,3,font,R0,NULL,NULL,&c,&l));say_dec((DWORD)c);say(" ");say_dec((DWORD)l);end_line();
 say("null c=");l=0x55;say_status(GdipMeasureString(g,A,3,font,R0,NULL,b,NULL,&l));say_words(b,4);say(" ");say_dec((DWORD)l);end_line();
 say("null l=");c=0x55;say_status(GdipMeasureString(g,A,3,font,R0,NULL,b,&c,NULL));say_words(b,4);say(" ");say_dec((DWORD)c);end_line();
 for(n=-3;n<6;n++){m0("len",n+3,0,A,n,R1,NULL);m0("len",n+3,1,B_,n,R1,NULL);}
 {static const U16 Z[]={'a',0,'b',0};static const U16 Z2[]={'a',0,0x4e00,0};m0("nul",3,0,Z,3,R0,NULL);m0("nul",3,1,Z2,3,R0,NULL);m0("nul",0,0,Z+1,-1,R0,NULL);m0("nul",0,1,Z+1,0,R1,NULL);m0("nul",0,2,Z+1,1,R1,NULL);}
 for(k=0;k<2;k++)for(i=0;i<32;i++){ if(k)GdipStringFormatGetGenericTypographic(&t),GdipCloneStringFormat(t,&q);else GdipCreateStringFormat(0,0,&q);GdipSetStringFormatTrimming(q,0);GdipSetStringFormatFlags(q,1u<<i);m0("flag A",k,i,A,5,R0,q);m0("flag B",k,i,B_,6,R0,q);m0("flag C",k,i,B_,6,R1,q);m0("flag D",k,i,A,5,R1,q);GdipDeleteStringFormat(q);}
 for(i=0;i<20;i++){GdipCreateFont(fam,0x41a00000,i,2,&font);m0("style A",i,0,A,5,R0,NULL);m0("style B",i,0,B_,6,R0,NULL);GdipDeleteFont(font);}font=keep;
 for(j=0;j<4;j++)for(i=0;i<10;i++)for(k=0;k<4;k++){REAL r[4]={0x40400000,0x40a00000,0x42480000,0x42480000};r[j]=V[i];GdipCreateStringFormat(k&2?0x4000:0,0,&q);GdipSetStringFormatTrimming(q,0);GdipSetStringFormatAlign(q,j&1);GdipSetStringFormatLineAlign(q,2);m0("rect",(int)(j*100+i),k,k&1?B_:A,k&1?6:5,r,q);GdipDeleteStringFormat(q);}
 for(i=1;i<32;i++){U16 s[4]={'a',(U16)i,'b',0};m0("ctl",i,0,s,3,R0,NULL);s[2]=0x4e00;m0("ctl",i,1,s,3,R0,NULL);m0("ctl",i,2,s,3,R1,NULL);}
 for(i=0;i<5;i++)for(j=0;j<3;j++){static const U16 L[]={0,0x409,0x411,0x401,0x41e};U16 s[]=u"12345";GdipCreateStringFormat(0,0,&q);GdipSetStringFormatDigitSubstitution(q,L[i],j);m0("dig",i,j,s,5,R0,q);GdipDeleteStringFormat(q);}
 for(i=0;i<3;i++){static const U16 L[]={0x409,0x411,0x401};GdipCreateStringFormat(0,L[i],&q);m0("lang",i,0,u"12\u4e00,\u3042",5,R1,q);GdipDeleteStringFormat(q);}
 say("err ");say_hex(GetLastError());end_line();
 {static const char*const N[]={"MS Gothic","MS PGothic","MS UI Gothic","Arial","Courier New"};for(i=0;i<5;i++)for(j=8;j<40;j+=3){GPOBJ f=named(N[i]);static const DWORD Z[]={0x41000000,0x41300000,0x41600000,0x41880000,0x41a00000,0x41b80000,0x41d00000,0x41e80000,0x42000000,0x420c0000,0x42180000};if(!f)continue;GdipCreateFont(f,Z[(j-8)/3],0,2,&font);m0(N[i],j,0,u"AVAfi fl To.",12,R0,NULL);m0(N[i],j,1,u"AV\u3042\u4e00\u3001ab",7,R0,NULL);m0(N[i],j,2,u"ii \uff71 WW",7,R0,NULL);}}
 GdiplusShutdown(token);g=NULL;font=NULL;m0("stopped",0,0,NULL,3,R0,NULL); gp_flush(); ExitProcess(42);
}
