#include "gdipxd.h"
#include "placefont.h"
static GPOBJ fam;
void entry(void){int h,i,p,t,z,x,y;DWORD token;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
 static const U16*const L[]={u"abcdef",u"ffffffffffffffff",u"ab cd ef a",u"a  b   c",u"eeeeeeeeeeeeeeeeee",u"f f f f f f f f f"};
 static const int Z[]={16*16,15*16+8,17*16+5};
 fam=family_of(PLACEFONT,sizeof PLACEFONT);
 open_canvas(0x26200a);GdipCreateSolidFill(0xff000000,&brush);
 for(p=0;p<2;p++)for(t=0;t<2;t++){GPOBJ fmt=new_format(t,p?0x4000|0x1000|0x40000000:0x4000|0x1000);
  for(z=0;z<3;z++){GPOBJ font=NULL;GdipCreateFont(fam,part(Z[z],4),0,2,&font);
   for(i=0;i<6;i++)for(h=1;h<6;h++){REAL r[4]={part(10*16+4,4),part(20,0),0,0};
    blank(0xffffffff);GdipSetTextRenderingHint(graphics,h);GdipDrawString(graphics,L[i],-1,font,r,fmt,brush);
    say_dec(p);say(" ");say_dec(t);say(" ");say_dec(Z[z]);say(" ");say_dec(i);say(" ");say_dec(h);say(" ");
    for(y=0;y<H;y++){for(x=0;x<W;x++)if(px[y][x]!=0xffffffff)break;if(x<W)break;}
    say_dec(y);y+=4;say(" ");
    for(x=0;x<W;x++){if(h==5){two(px[y][x]>>16);two(px[y][x]>>8);}two(px[y][x]);}
    end_line();}}}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
