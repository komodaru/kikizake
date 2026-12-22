#include "gdiplus.h"
#include "gdipbmp.h"
static unsigned short px[4096*4];
void entry(void){DWORD i; GPOBJ im=NULL; BITMAPDATA d={0,0,0,0,NULL,0};
 out=GetStdHandle(STD_OUTPUT_HANDLE); gp_start();
 for(i=0;i<4096;i++){ px[i*4]=(unsigned short)next_random();px[i*4+1]=(unsigned short)next_random();px[i*4+2]=(unsigned short)next_random();px[i*4+3]=(unsigned short)(i<1024?next_random()&15:i<2048?next_random()&255:next_random()&8191);}
 GdipCreateBitmapFromScan0(4096,1,32768,0x001c400e,(PIXEL_BYTE*)px,&im);
 GdipBitmapLockBits(im,NULL,1,0x0034400d,&d);
 for(i=0;i<4096;i++){say_bytes((PIXEL_BYTE*)(px+i*4),8);say(" ");say_bytes(d.scan0+i*8,8);end_line();}
 gp_flush();ExitProcess(42);}
