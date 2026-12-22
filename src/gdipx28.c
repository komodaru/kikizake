#include "gdiplus.h"
#include "gdiptext.h"
#include "gdipbmp.h"
#include "seds.h"
IMPORT DWORD WINAPI GdipCreateSolidFill(DWORD color, GPOBJ *made);
IMPORT DWORD WINAPI GdipDrawString(GPOBJ graphics, const U16 *text, int length, GPOBJ font, const REAL *rect, GPOBJ format, GPOBJ brush);
#define W 1200
#define H 40
static DWORD px[H][W];static GPOBJ image,graphics,brush,fmt;
static int at[70],cnt;
static void go(GPOBJ font,const U16*s){REAL r[4]={part(10,0),0,0,0};int x,y=9;for(x=0;x<W;x++)px[y][x]=0xffffffff;
 GdipDrawString(graphics,s,-1,font,r,fmt,brush);cnt=0;for(x=0;x<W;x++)if(px[y][x]!=0xffffffff&&(!x||px[y][x-1]==0xffffffff)&&cnt<70)at[cnt++]=x;}
void entry(void){DWORD token;DWORD i,x,a;out=GetStdHandle(STD_OUTPUT_HANDLE);token=gp_start();
static unsigned char copies[40][sizeof SV];
 static const char*const PP[]={"LLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLLsL","LLLLLLLLLLLLLLLLLLLLLLLLLLLLLsLLLLLLLLLLLLLLLLLLLLLLLLLLLsL","LLLLLLLLLLLLLLLLLLsLLLLLLLLLLLLLLLLLLsLLLLLLLLLLLLLLLLLsL"};static const int EM[]={20,20,20};
 GdipCreateBitmapFromScan0(W,H,W*4,0x26200a,(PIXEL_BYTE*)px,&image);GdipGetImageGraphicsContext(image,&graphics);GdipSetPageUnit(graphics,2);GdipCreateSolidFill(0xff000000,&brush);GdipSetTextRenderingHint(graphics,1);
 fmt=new_format(1,0x5000);
 for(a=0;a<4;a++){DWORD w=180+350*a,j;GPOBJ fam;for(x=0;x<sizeof SV;x++)copies[a][x]=SV[x];copies[a][HMTX+4]=w>>8;copies[a][HMTX+5]=w;for(j=0;j<sizeof NAMES/sizeof NAMES[0];j++){copies[a][NAMES[j]]='0'+a/10;copies[a][NAMES[j]+2]='0'+a%10;}
  fam=family_of(copies[a],sizeof SV);
 for(x=0;x<27;x++){GPOBJ font=NULL;GdipCreateFont(fam,part(8+x,0),0,2,&font);for(i=0;i<26;i+=25){U16 s[90];int n=0,k;for(k=0;PP[1][k];k++)s[n++]=PP[1][k]=='s'?32:65+i;s[n]=0;go(font,s);
  say_dec(w);say(" ");say_dec(8+x);say(" ");say(PP[1]);say(" ");say_dec(i);say(":");for(k=0;k<cnt;k++){say(" ");say_dec(at[k]);}end_line();}}}
 GdiplusShutdown(token);gp_flush();ExitProcess(42);}
