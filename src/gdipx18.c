#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "xeds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 640
#define H 40
static DWORD px[H][W];static GPOBJ image,graphics,brush;
static void run(const char*tag,GPOBJ font,GPOBJ fmt,const U16*s,int sixteenths){REAL r[4]={part(sixteenths,4),part(10,0),0,0};int x,y;
 for(y=0;y<H;y++)for(x=0;x<W;x++)px[y][x]=0xffffffff;
 GdipDrawString(graphics,s,-1,font,r,fmt,brush);
 say(tag);say_dec((DWORD)sixteenths);say(":");y=22;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)){say(" ");say_dec((DWORD)x);}
 end_line();}
void entry(void){DWORD token;int k,f,i,b,n,e;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();GPOBJ fams[5],fmt[2];
 static const U16 BASE[3]={65,0x3042,0xff71};static const char*const T[2]={"plain ","typo "};static const char*const D[]={"0 ","1 ","2 ","3 ","4 ","5 ","6 "};
 static const int EM[]={20,16,24};
 static const U16*const MIX[]={u"FAFAFAFA",u"\u3047AB\u3047CDE\u3047",u"ABCDEABCDE",u"\u3042\u3043\uff71\uff72\u3044\u3045",u"\u3047\uff71\u3047\uff75\uff75\uff75\u3047",u"\u3047A\u3044BE\u3047",u"EEEEE\u3047EEEEE"};
 fams[0]=family_of(XV0,sizeof XV0);fams[1]=family_of(XV1,sizeof XV1);fams[2]=family_of(XV2,sizeof XV2);fams[3]=family_of(XV3,sizeof XV3);
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 fmt[0]=new_format(0,0x5000);fmt[1]=new_format(1,0x5000);
 for(e=0;e<3;e++)for(k=0;k<4;k++){GPOBJ font=NULL;GdipCreateFont(fams[k],part(EM[e],0),0,2,&font);
  for(f=0;f<2;f++){
   for(b=0;b<3;b++)for(i=0;i<6;i++){U16 s[16];for(n=0;n<12;n++)s[n]=BASE[b]+i;s[12]=0;say(D[e]);say(D[k]);say(T[f]);say(D[b]);say(D[i]);run("",font,fmt[f],s,160);}
   for(i=0;i<7;i++){say(D[e]);say(D[k]);say(T[f]);say("m ");say(D[i]);run("",font,fmt[f],MIX[i],160);say(D[e]);say(D[k]);say(T[f]);say("m ");say(D[i]);run("",font,fmt[f],MIX[i],167);}
  }}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
