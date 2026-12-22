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
  GdipCreatePen1(0xffffffff,ONE,0,&p);
  for(i=0;i<2400;i++){
    int e[4],r=3+i%21,W=i%5==4?16:7+i%3,H=i%5==4?9:5+i%2;
    gp_seed=(DWORD)i+5000u;
    e[0]=3-between(0,1<<r);e[1]=2-between(-1<<(r-1),1<<r);
    e[2]=3+(i%3==0?3-e[0]+between(-1,1):between(0,1<<(r-i%4%(r-1))));
    e[3]=2+(i%3==0?2-e[1]+between(-1,1):between(-1<<(r-i%4%(r-1)),1<<(r-1)));
    if(i&1){int q=e[0];e[0]=e[2];e[2]=q;q=e[1];e[1]=e[3];e[3]=q;}
    for(k=0;k<256;k++)px[k]=0;
    GdipCreateBitmapFromScan0(W,H,W*4,PARGB,(void*)px,&b);GdipGetImageGraphicsContext(b,&g);
    GdipSetSmoothingMode(g,3);GdipDrawLineI(g,p,e[0],e[1],e[2],e[3]);
    si(W);si(H);for(k=0;k<4;k++)si(e[k]);say(" =");
    for(y=0;y<H;y++){DWORD m=0;for(k=0;k<W;k++)if(px[y*W+k])m|=1u<<k;say(" ");say_dec(m);}
    say("\n");GdipDeleteGraphics(g);GdipDisposeImage(b);
  }
  GdiplusShutdown(t);gp_flush();ExitProcess(42);
}
