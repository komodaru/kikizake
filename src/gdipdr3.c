#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdippaint.h"
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ graphics, GPOBJ pen, int x1, int y1, int x2, int y2);
static DWORD px[400*400];
static void si(int v){say(" ");if(v<0)say("-");say_dec(v<0?0u-(DWORD)v:(DWORD)v);}
static void one(int size,REAL w,int unit,int mode,int page,REAL scale,const int*e){
  GPOBJ b=NULL,g=NULL,p=NULL;int i,x0=9999,y0=9999,x1=-1,y1=-1,n=0;DWORD sum=0,st,cs;
  for(i=0;i<size*size;i++)px[i]=0;
  cs=GdipCreatePen1(0xffffffff,w,unit,&p);
  GdipCreateBitmapFromScan0(size,size,size*4,PARGB,(void *)px,&b);
  GdipGetImageGraphicsContext(b,&g);
  GdipSetPageUnit(g,page);GdipSetPageScale(g,scale);GdipSetSmoothingMode(g,mode);
  st=GdipDrawLineI(g,p,e[0],e[1],e[2],e[3]);
  for(i=0;i<size*size;i++)if(px[i]){int x=i%size,y=i/size;if(x<x0)x0=x;if(x>x1)x1=x;if(y<y0)y0=y;if(y>y1)y1=y;n++;sum+=px[i]>>24;}
  say_words(&w,1);si(unit);si(mode);si(page);say_words(&scale,1);for(i=0;i<4;i++)si(e[i]);
  say("=");say_status(cs);say_status(st);si(n);si((int)sum);si(x0);si(y0);si(x1);si(y1);say("\n");
  GdipDeleteGraphics(g);GdipDisposeImage(b);GdipDeletePen(p);
}

static const REAL W[]={0x80000001,1,0x2f800000,0x31000000,0x32000000,0x32800000,0x33000000,0x33400000,0x33800000,0x33c00000,0x34000000,0x34400000,0x34800000,0x35000000,0x35800000,0x36800000,0x38000000,0x3f800000,0x7f7fffff,0xff7fffff,0x7f800000,0xff800000,0x60000000,0x50000000};
static const REAL N[]={0x80000000,0xba83126f,0xbf000000,0xbf800000,0xc0a00000,0xc2c80000,0,0x3a83126f,0x3e800000,0x3f800000};
static const REAL P[]={0x3f000000,0x3f800000,0x3fb00000,0x3fc00000,0x3fc00001,0x3ff00000,0x40400000,0x41000000};
static const REAL T[]={0x3f8fffff,0x3f900000,0x3f900001,0x3c7fffff,0x3c800000,0x3c800001,0x4095ffff,0x40960000,0x40960001,0x3ecb3333,0x3ecb3332,0x3ecb3334,0x3fc00000,0x3fc00001,0x3fbfffff};
static const int S[][4]={{4,5,12,9},{4,8,12,8},{8,4,8,12},{8,8,8,8}};
void entry(void){
  DWORD t;int u,i,k,m;out=GetStdHandle(STD_OUTPUT_HANDLE);t=gp_start();
  for(u=0;u<=6;u++){if(u==1)continue;
    for(i=0;i<24;i++)for(k=0;k<4;k++)for(m=3;m<=4;m++)one(16,W[i],u,m,2,ONE,S[k]);
    for(i=0;i<10;i++)for(k=0;k<8;k++){one(40,N[i],u,3,2,P[k],S[0]);one(40,N[i],u,4,2,P[k],S[1]);}
    for(i=0;i<15;i++){one(16,T[i],u,3,2,ONE,S[0]);one(16,T[i],u,3,2,0x40000000,S[0]);}
  }
  GdiplusShutdown(t);gp_flush();ExitProcess(42);
}
