#include "gdiplus.h"
#include "gdipshow.h"
static unsigned char one1[HEIGHT][WIDTH];
static GPOBJ patched(void){
  static unsigned char buf[12000000]; DWORD got=0,i; GPOBJ col=NULL,fam=NULL; HANDLE h=CreateFileA("C:\\Windows\\Fonts\\msgothic.ttc",0x80000000u,1,NULL,3,0,NULL);
  ReadFile(h,buf,sizeof buf,&got,NULL); say("read ");say_dec(got);
  for(i=0;i<8192;i++) if(buf[i]=='L'&&buf[i+1]=='T'&&buf[i+2]=='S'&&buf[i+3]=='H'){buf[i+3]='J';say(" x");}
  end_line(); GdipNewPrivateFontCollection(&col); GdipPrivateAddMemoryFont(col,buf,(int)got);
  GdipCreateFontFamilyFromName(u"MS PGothic",col,&fam); return fam; }
void entry(void){
  static const int R[3][2]={{0x3041,0x3093},{0x30a1,0x30f6},{0xff66,0xff9d}};
  REAL at[4]={0x41200000,0x41200000,0,0};
  DWORD token=show_start(); GPOBJ pl=new_format(FALSE,0),ty=new_format(TRUE,NO_CLIP|NO_WRAP); int n,s,r,c,x,y,d; (void)ty;
  for(n=0;n<2;n++){ GPOBJ fam=n?patched():named(u"MS PGothic");
  for(s=n?7:18;s<(n?27:28);s++){ GPOBJ f=new_font(fam,part(s,0));
    for(r=0;r<3;r++){ say("ad ");say_dec(n);say(" ");say_dec(s);say(" ");say_dec(r);say("=");
    for(c=R[r][0];c<=R[r][1];c++){ U16 t[3]; t[0]=t[1]=(U16)c;t[2]=0;
      canvas(ARGB,WHITE); GdipSetTextRenderingHint(graphics,n?1:3); GdipDrawString(graphics,t,1,f,at,pl,black);
      for(y=0;y<HEIGHT;y++)for(x=0;x<WIDTH;x++) one1[y][x]=pixels[y][x]!=WHITE;
      canvas(ARGB,WHITE); GdipSetTextRenderingHint(graphics,n?1:3); GdipDrawString(graphics,t,2,f,at,pl,black);
      for(d=0;d<40;d++){ int ok=1; for(y=8;ok&&y<44;y++)for(x=0;x<90;x++) if((pixels[y][x]!=WHITE)!=(one1[y][x]||(x>=d&&one1[y][x-d]))){ok=0;break;} if(ok)break; }
      say(" ");say_dec(d); }
    end_line(); }
    GdipDeleteFont(f); } }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
