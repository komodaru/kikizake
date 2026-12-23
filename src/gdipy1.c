#define EARLY 0
#define NEXT 1
#include "gdiplus.h"
#include "gdipshow.h"
IMPORT BOOL WINAPI SystemParametersInfoA(UINT action, UINT param, void *value, UINT flags);
IMPORT int WINAPI GetSystemMetrics(int index);
static void state(void){DWORD v=9,k=9,c=9;SystemParametersInfoA(0x4a,0,&v,0);SystemParametersInfoA(0x200a,0,&k,0);SystemParametersInfoA(0x200c,0,&c,0);say("set ");say_dec(v);say(" ");say_dec(k);say(" ");say_dec(c);say(" remote ");say_dec(GetSystemMetrics(0x1000));end_line();}
void entry(void){
  DWORD token,h; GPOBJ pg,pl; REAL a[4]={0x41200000,0x41200000,0,0};
  if(EARLY){ out = GetStdHandle(STD_OUTPUT_HANDLE); state(); }
  token=show_start(); pg=named(u"MS PGothic");pl=new_format(FALSE,0);
  for(h=0;h<6;h++) one("prop",0,24,u"Ag\u6f22",new_font(pg,part(24,0)),a,pl,h);
  state();
  SystemParametersInfoA(0x4b,NEXT>0,NULL,0); if(NEXT)SystemParametersInfoA(0x200b,0,(void*)NEXT,0);
  state();
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
