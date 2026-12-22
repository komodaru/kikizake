#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCloneImage(GPOBJ image, GPOBJ *made);
void entry(void){ DWORD i; GPOBJ a[8]; BITMAPDATA d={9,9,9,9,NULL,9}; out=GetStdHandle(STD_OUTPUT_HANDLE); gp_start();
 for(i=0;i<5;i++){ a[i]=(GPOBJ)UNSET; say("M "); say_status(GdipCreateBitmapFromScan0(0x8000,0x7000,0,0x00030803,NULL,&a[i])); say_words((DWORD*)&a[i],1); end_line(); gp_flush(); }
 { GPOBJ c=NULL,s=new_bitmap(3,3,ARGB); say_status(GdipCloneImage(a[0],&c)); say(" "); say_status(GdipBitmapSetPixel(c,0,0,0xffffffff)); say(" "); say_status(GdipBitmapLockBits(c,NULL,1,0x00030803,&d)); say_words((DWORD*)&d,6); say(" "); say_status(GdipBitmapUnlockBits(c,&d)); say_status(GdipDisposeImage(c)); 
  say_status(GdipBitmapLockBits(a[0],NULL,1,ARGB,&d)); say_words((DWORD*)&d,6); (void)s; end_line(); }
 gp_flush(); ExitProcess(42);}
