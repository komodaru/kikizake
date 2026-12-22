#include "gdipxd.h"
static GPOBJ fmt;
static void one(const U16*face,int size8,const U16*s,int x100,int y100,int h,int style){
  GPOBJ fam=NULL,font=NULL;REAL r[4]={part(x100,0),part(y100,0),0,0};int n=0;
  r[0]=part(x100,6);r[1]=part(y100,6);
  GdipCreateFontFamilyFromName(face,NULL,&fam);GdipCreateFont(fam,part(size8,3),style,2,&font);
  say("== ");say_hex(face[3]);say(" ");say_dec(size8);say(" ");say_dec(x100);say(" ");say_dec(y100);say(" ");say_dec(style);
  while(s[n]){say(" ");say_hex(s[n++]);}
  end_line();
  blank(0xffffffff);GdipSetTextRenderingHint(graphics,h);GdipDrawString(graphics,s,-1,font,r,fmt,brush);say("h");say_dec(h);dump(0xffffffff,h==5);
  GdipDeleteFont(font);
}
void entry(void){DWORD token,i,j,k;
 static const int S[]={16,24};
 static const U16*const T[]={u"A",u"g",u"1",u"\u00e9",u"\u03b1",u"\u042f",u"\u3042",u"\u30a2",u"\uff71",u"\u6f22",u"\u3001",u"\u25a1",u"\uff01",u"\uff21",u"AB",u"\u3042A",u"A\u3042",u"\u3042\u6f22",u"\u6f22A\u6f22"};
 static const int X[][2]={{20*64,20*64},{20*64+16,20*64},{20*64+40,20*64},{20*64,20*64+16},{20*64,20*64+32}};
 out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();fmt=new_format(TRUE,0x4000|0x1000);
 open_canvas(0x26200a);GdipCreateSolidFill(0xff000000,&brush);
 for(i=0;i<2;i++)for(j=0;j<19;j++)for(k=0;k<5;k++){if(k&&i)continue;one(u"MS Gothic",S[i]*8,T[j],X[k][0],X[k][1],4,0);if(k==0)one(u"MS PGothic",S[i]*8,T[j],X[k][0],X[k][1],4,0);}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
