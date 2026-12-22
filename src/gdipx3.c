#include "gdipxd.h"
#ifndef GGO
IMPORT DWORD WINAPI GetGlyphOutlineW(HDC dc,DWORD ch,DWORD fmt,void*gm,DWORD size,void*buf,const DWORD*mat);
IMPORT HGDIOBJ WINAPI CreateFontW(int h,int w,int e,int o,int wt,DWORD i,DWORD u,DWORD s,DWORD cs,DWORD op,DWORD cp,DWORD q,DWORD pf,const U16*face);
#endif
static unsigned char buf[8192];static GPOBJ fmt;
static void ggo(HDC dc,U16 c,DWORD f,const char*n){
  static const DWORD M[4]={0x10000,0,0,0x10000};struct{DWORD w,h;long x,y;short ix,iy;}g;DWORD i,j,s,r;
  r=GetGlyphOutlineW(dc,c,f,&g,sizeof buf,buf,M);say(n);
  if(r==0xffffffff||r==0){say(" none");end_line();return;}
  say(" ");say_dec(g.w);say(" ");say_dec(g.h);say(" ");say_dec((DWORD)(g.x+100));say(" ");say_dec((DWORD)(g.y+100));say(" ");say_dec((DWORD)g.ix);end_line();
  s=(f&255)==1?(g.w+31)/32*4:(g.w+3)&~3u;
  for(j=0;j<g.h;j++){for(i=0;i<g.w;i++)two((f&255)==1?(DWORD)(buf[j*s+i/8]>>(7-i%8)&1):buf[j*s+i]);end_line();}
}
static void both(const U16*face,int size8,const U16*s,int gdi){
  GPOBJ fam=NULL,font=NULL;int h;REAL r[4]={part(20,0),part(20,0),0,0};
  GdipCreateFontFamilyFromName(face,NULL,&fam);GdipCreateFont(fam,part(size8,3),0,2,&font);
  say("== ");say_hex(face[3]);say(" ");say_dec(size8);say(" ");say_hex(s[0]);end_line();
  for(h=1;h<6;h++){blank(0xffffffff);GdipSetTextRenderingHint(graphics,h);GdipDrawString(graphics,s,-1,font,r,fmt,brush);say("h");say_dec(h);dump(0xffffffff,h==5);}
  if(gdi){HDC dc=CreateCompatibleDC(NULL);HGDIOBJ f=CreateFontW(-gdi,0,0,0,400,0,0,0,1,0,0,0,0,face);SelectObject(dc,f);
    ggo(dc,s[0],1,"g1");ggo(dc,s[0],5,"g4");ggo(dc,s[0],0x101,"u1");ggo(dc,s[0],0x105,"u4");DeleteDC(dc);DeleteObject(f);}
  GdipDeleteFont(font);
}
void entry(void){DWORD token,i,j;
 static const int S[]={9,12,16,20,22,23,24,32,48};static const U16*const T[]={u"A",u"\u3042",u"\u6f22"};static const int Q[]={162,164,166,100,196,190,28,250};
 out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();fmt=new_format(TRUE,0x4000|0x1000);
 open_canvas(0x26200a);GdipCreateSolidFill(0xff000000,&brush);
 for(i=0;i<9;i++)for(j=0;j<3;j++){both(u"MS Gothic",S[i]*8,T[j],S[i]);if(j<2)both(u"Arial",S[i]*8,j?u"g":u"R",S[i]);}
 for(i=0;i<8;i++)for(j=0;j<2;j++){both(u"MS Gothic",Q[i],T[j],Q[i]/8);both(u"MS Gothic",Q[i],T[j],Q[i]/8+1);}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
