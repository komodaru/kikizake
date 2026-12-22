#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdippaint.h"
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ graphics, GPOBJ pen, int x1, int y1, int x2, int y2);
static DWORD px[256];

static void si(int v){say(" ");if(v<0)say("-");say_dec(v<0?0u-(DWORD)v:(DWORD)v);}
static GPOBJ b,g;static BITMAPDATA data;
static void one(REAL w,int unit,int mode,REAL scale,const int*e){
  GPOBJ p=NULL;int i;
  GdipCreatePen1(0xffffffff,w,unit,&p);
  GdipSetPageUnit(g,2);GdipSetPageScale(g,scale);GdipSetSmoothingMode(g,mode);
  say_words(&w,1);si(unit);si(mode);say_words(&scale,1);for(i=0;i<4;i++)si(e[i]);
  say("=");say_status(GdipDrawLineI(g,p,e[0],e[1],e[2],e[3]));say("\n");
  GdipDeletePen(p);
}
static const REAL W[]={0,0x3a83126f,0x3f000000,0x3f7fffff,0x3f800000,0x3f800001,0x3fc00000,0x3fffffff,0x40000000,0x40000001,0x40400000,0x40800000,0x40800001,0xc0400000};
static const int S[][4]={{-1,3,-1,8},{-2,3,-2,8},{-3,3,-3,8},{-4,3,-4,8},{-5,3,-5,8},{3,-1,8,-1},{3,-2,8,-2},{3,-3,8,-3},{3,-4,8,-4},{16,3,16,8},{17,3,17,8},{18,3,18,8},{19,3,19,8},{20,3,20,8},{3,16,8,16},{3,17,8,17},{3,18,8,18},{3,19,8,19},{3,20,8,20},{-9,-2,-1,-1},{17,18,19,20},{5,5,5,5}};
static const int U[]={0,2,3,5,6};
static const int V[]={0x3fffffff,0x40000000,0x40000040,0x40000080,0x40000081,0x40000100,0x7fffff00,0x7fffff80,0x7fffffff};
static const REAL Q[]={0x3a000000,0x3a1c3fff,0x3a1c4000,0x3a1c4001,0x3a800000};
static const REAL HUGE_WIDTH[]={0x4d800000,0x4dffffff,0x4e000000,0x4e000001,0x4e7fffff,0x4e800000,0x4e800001,0x4effffff,0x4f000000,0x4f000001};
void entry(void){
  DWORD t;int u,i,k,m;const int rect[4]={0,0,2,2};out=GetStdHandle(STD_OUTPUT_HANDLE);t=gp_start();
  for(i=0;i<256;i++)px[i]=0;
  GdipCreateBitmapFromScan0(16,16,64,PARGB,(void*)px,&b);GdipGetImageGraphicsContext(b,&g);
  GdipBitmapLockBits(b,rect,3,PARGB,&data);
  for(u=0;u<5;u++)for(i=0;i<14;i++)for(k=0;k<22;k++)for(m=3;m<=4;m++)one(W[i],U[u],m,ONE,S[k]);
  for(i=0;i<14;i++)for(k=0;k<22;k++){one(W[i],0,3,0x3f000000,S[k]);one(W[i],0,3,0x40000000,S[k]);}
  for(i=0;i<9;i++)for(m=3;m<=4;m++)for(k=0;k<8;k++)for(u=0;u<2;u++){
    int v=V[i];const int E[8][4]={{v,1,v,2},{-v,1,-v,2},{0,1,v,2},{-v,1,0,2},{1,v,2,v},{1,-v,2,-v},{1,0,2,v},{1,-v,2,0}};
    one(u?0x41000000:ONE,0,m,ONE,E[k]);}
  for(i=0;i<9;i++)for(k=0;k<9;k++)for(m=3;m<=4;m++){int e[4];e[0]=-V[i];e[1]=1;e[2]=V[k];e[3]=2;one(ONE,0,m,ONE,e);}
  for(i=0;i<10;i++)for(u=0;u<5;u++)for(m=3;m<=4;m++)one(HUGE_WIDTH[i],U[u],m,ONE,S[0]);
  for(i=0;i<5;i++)for(u=0;u<3;u++)for(m=3;m<=4;m++){static const int A[3][4]={{0,0,1,0},{0,0,1,1},{0,0,1,5000}};
    one(ONE,0,m,Q[i],A[u]);one(0x40000000,2,m,Q[i],A[u]);one(0,2,m,Q[i],A[u]);}
  GdiplusShutdown(t);gp_flush();ExitProcess(42);
}
