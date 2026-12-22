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
static const REAL W[]={0,0x80000000,0x3a83126f,0xba83126f,0x3c23d70a,0xbc23d70a,0x3e000000,0xbe000000,0x3ecccccd,0xbecccccd,0x3f000000,0xbf000000,0x3f800000,0xbf800000,0x3f900000,0x3f910000,0x40000000,0xc0000000,0x40400000,0xc0400000,0x40980000,0x40a00000,0x41200000,0xc1200000,0x42c80000};
static const int E[][4]={{100,120,300,200},{120,100,200,300},{100,200,300,200},{200,100,200,300},{200,200,203,202}};
static const int S[][4]={{4,5,12,9},{5,4,8,12},{4,8,12,8},{8,4,8,12},{8,8,9,9}};
void entry(void){
  DWORD t;int u,i,k,m;out=GetStdHandle(STD_OUTPUT_HANDLE);t=gp_start();
  for(u=0;u<=6;u++){if(u==1)continue;for(i=0;i<25;i++)for(k=0;k<5;k++)for(m=3;m<=4;m++){
    one(16,W[i],u,m,2,ONE,S[k]);}}
  for(u=0;u<=6;u++){if(u==1)continue;for(i=0;i<25;i+=2)for(k=0;k<2;k++)one(400,W[i],u,3,2,ONE,E[k]);}
  for(u=0;u<=6;u++){if(u==1)continue;for(i=0;i<25;i+=2)for(k=2;k<=6;k++)one(16,W[i],u,4,k,k==4?0x3c23d70a:ONE,S[0]);}
  GdiplusShutdown(t);gp_flush();ExitProcess(42);
}
