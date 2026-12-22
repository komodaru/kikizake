#include "gdiplus.h"
#include "gdipbmp.h"
#include "gdippaint.h"
IMPORT DWORD WINAPI GdipCreatePen1(DWORD color, REAL width, int unit, GPOBJ *made);
IMPORT DWORD WINAPI GdipDeletePen(GPOBJ pen);
IMPORT DWORD WINAPI GdipDrawLineI(GPOBJ graphics, GPOBJ pen, int x1, int y1, int x2, int y2);
static DWORD px[256];


static void si(int v){say(" ");if(v<0)say("-");say_dec(v<0?0u-(DWORD)v:(DWORD)v);}
static int between(int low,int high){return low+(int)(next_random()%(DWORD)(high-low+1));}

void entry(void){
  DWORD t;int i,k,y;GPOBJ b,g,p=NULL;out=GetStdHandle(STD_OUTPUT_HANDLE);t=gp_start();
  for(i=0;i<2000;i++){
    int e[4],W=7,H=5,m=i%4<2?3:3+i%4-1,big=i%16<8?0x7ffff0:i%16<12?0x3fffff:0x5fffff,bend=i%32<16;
    REAL w=i%8<4?ONE:0x40a00000;
    int A,B;
    gp_seed=(DWORD)i+9000u;
    A=between(big/2,big);B=bend?between(0,A):between(0,1<<(i%23));
    if(i%3==0)B=-B;
    e[0]=3-A;e[1]=2-B;e[2]=3+(i%5==0?A/2:A);e[3]=2+(i%5==0?B/2:B)+between(-1,1);
    if(i&2){k=e[0];e[0]=e[1];e[1]=k;k=e[2];e[2]=e[3];e[3]=k;}
    if(i%7<3){k=e[0];e[0]=e[2];e[2]=k;k=e[1];e[1]=e[3];e[3]=k;}
    for(k=0;k<256;k++)px[k]=0;
    GdipCreatePen1(0xffffffff,w,0,&p);
    GdipCreateBitmapFromScan0(W,H,W*4,PARGB,(void*)px,&b);GdipGetImageGraphicsContext(b,&g);
    GdipSetSmoothingMode(g,m);GdipDrawLineI(g,p,e[0],e[1],e[2],e[3]);
    si(m);say(" ");say_words(&w,1);for(k=0;k<4;k++)si(e[k]);say(" =");
    for(y=0;y<H;y++){say(" ");for(k=0;k<W;k++){PIXEL_BYTE a=(PIXEL_BYTE)(px[y*W+k]>>24);say_bytes(&a,1);}}
    say("\n");GdipDeleteGraphics(g);GdipDisposeImage(b);GdipDeletePen(p);
  }
  GdiplusShutdown(t);gp_flush();ExitProcess(42);
}
