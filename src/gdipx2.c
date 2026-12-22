#include "gdipxd.h"
#include "drawfont.h"
static GPOBJ fam,fmt,font;
static void row(int hint,const U16*s,DWORD ink,DWORD back,DWORD fmtp,int con){
  REAL r[4]={part(10,0),part(10,0),0,0};DWORD st;int x;GPOBJ b;
  open_canvas(fmtp);GdipCreateSolidFill(ink,&b);if(con>=0)GdipSetTextContrast(graphics,con);
  blank(back);GdipSetTextRenderingHint(graphics,hint);
  st=GdipDrawString(graphics,s,-1,font,r,fmt,b);
  say(s[0]=='F'?"F":"G");say(" h");say_dec(hint);say(" ");say_hex(ink);say(" ");say_hex(back);say(" ");say_hex(fmtp);say(" c");if(con<0)say("-");else say_dec(con);say(" =");say_dec(st);
  for(x=8;x<(s[0]=='F'?30:56);x++){say(" ");say_hex(px[59][x]);}end_line();
}
void entry(void){int h,i,j,k;DWORD token;
 static const DWORD INK[]={0xff000000,0xffffffff,0xffff0000,0xff808080,0xff2060a0,0x80000000,0x80ffffff,0x40ff8020};
 static const DWORD BACK[]={0xffffffff,0xff000000,0xff4080c0,0xff808080,0x00000000,0x80204060,0x00ffffff};
 static const DWORD F[]={0x26200a,0x22009,0xe200b};
 out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 fam=family_of(DRAWFONT,sizeof DRAWFONT);fmt=new_format(TRUE,0x4000|0x1000);GdipCreateFont(fam,part(64,0),0,2,&font);
 for(h=3;h<6;h+=2)for(i=-1;i<13;i++)row(h,h==3?u"F":u"G",0xff000000,0xffffffff,0x26200a,i);
 for(h=3;h<6;h+=2)for(k=0;k<3;k++)for(i=0;i<8;i++)for(j=0;j<7;j++)row(h,h==3?u"F":u"G",INK[i],BACK[j],F[k],-1);
 for(h=1;h<3;h++)row(h,u"F",0xff000000,0xffffffff,0x26200a,-1);
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
