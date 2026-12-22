#include "gdiplus.h"
#include "gdipshow.h"
#include "drawfont.h"
IMPORT DWORD WINAPI GdipDeleteBrush(GPOBJ brush);
typedef struct { UINT x,y; int ox,oy; short ix,iy; } GM;
IMPORT HGDIOBJ WINAPI CreateFontW(int h,int w,int e,int o,int wt,DWORD i,DWORD u,DWORD s,DWORD cs,DWORD op,DWORD cp,DWORD q,DWORD p,const U16*f);
IMPORT DWORD WINAPI GetGlyphOutlineW(HDC dc, UINT ch, UINT f, GM *m, DWORD n, void *b, const DWORD *mat);
static DWORD buf[4096];
static const DWORD ID[4]={0x10000,0,0,0x10000};
static void glyph(HDC dc, const char *n, int size, UINT ch, UINT f){
  GM m; DWORD i, got; got=GetGlyphOutlineW(dc,ch,f,&m,sizeof buf,buf,ID);
  say("gdi "); say(n); say(" "); say_dec(size); say(" "); say_hex(ch); say(" "); say_dec(f); say(" "); say_dec(got); say(" "); say_dec(m.x); say(" "); say_dec(m.y); say(" "); say_hex(m.ox); say(" "); say_hex(m.oy); say(" "); say_hex(m.ix); say(":");
  if(got<sizeof buf) for(i=0;i<(got+3)/4;i++){say(" ");say_hex(buf[i]);}
  end_line();
}
/* touched map: '.' same, 'r' round trip, '#' other */
static void map(const char*n,DWORD k,const U16*t,GPOBJ font,const REAL*at,GPOBJ fmt,int hint){
  DWORD back=0x80204060u; int x,y,l=WIDTH,r=0,p=HEIGHT,b=0;
  canvas(ARGB,back); GdipSetTextRenderingHint(graphics,hint);
  GdipDrawString(graphics,t,-1,font,at,fmt,black);
  for(y=0;y<HEIGHT;y++)for(x=0;x<WIDTH;x++)if(pixels[y][x]!=back){l=x<l?x:l;r=x>=r?x+1:r;p=y<p?y:p;b=y+1;}
  say("map ");say(n);say(" ");say_dec(k);say(" ");say_dec(hint);say("=");say_dec(l);say(" ");say_dec(p);say(" ");say_dec(r);say(" ");say_dec(b);end_line();
  for(y=p;y<b;y++){say("|");for(x=l;x<r;x++)say(pixels[y][x]==back?".":(pixels[y][x]>>24)==0x80?"r":"#");end_line();}
}
static void edge(const char*n,int k,GPOBJ font,GPOBJ fmt,int hint,int x,int y,int w,int h){
  REAL at[4]; int l=WIDTH,r=0,p=HEIGHT,b=0,i,j;
  at[0]=part(x,5);at[1]=part(y,5);at[2]=part(w,5);at[3]=part(h,5);
  canvas(ARGB,WHITE);GdipSetTextRenderingHint(graphics,hint);GdipDrawString(graphics,u"\u2588\u2588\u2588",-1,font,at,fmt,black);
  for(j=0;j<HEIGHT;j++)for(i=0;i<WIDTH;i++)if(pixels[j][i]!=WHITE){l=i<l?i:l;r=i>=r?i+1:r;p=j<p?j:p;b=j+1;}
  say("edge ");say(n);say(" ");say_dec(k);say(" ");say_dec(hint);say("=");say_dec(l);say(" ");say_dec(p);say(" ");say_dec(r);say(" ");say_dec(b);end_line();
}
void entry(void){
  static const REAL AT[4]={0x41200000,0x41200000,0,0}; static const REAL BOX[4]={0x41240000,0x41240000,0x42100000,0x41e40000};
  static const int SZ[]={7,8,9,13,20,21,22,23,24}; static const UINT CH[]={'g','A',0x6f22,0xff71};
  DWORD token=show_start(); GPOBJ go=named(u"MS Gothic"),pg=named(u"MS PGothic"),df=family_of(DRAWFONT,sizeof DRAWFONT),ty=new_format(TRUE,NO_CLIP|NO_WRAP),pl=new_format(FALSE,0),nw=new_format(FALSE,NO_WRAP),ce=new_format(FALSE,NO_WRAP);
  HDC dc=CreateCompatibleDC(NULL); int i,j,k,h;
  for(i=0;i<9;i++)for(k=0;k<2;k++){ HGDIOBJ f=CreateFontW(-SZ[i],0,0,0,400,0,0,0,1,0,0,0,0,k?u"MS PGothic":u"MS Gothic"); SelectObject(dc,f);
    for(j=0;j<4;j++){glyph(dc,k?"p":"m",SZ[i],CH[j],1);glyph(dc,k?"p":"m",SZ[i],CH[j],2);glyph(dc,k?"p":"m",SZ[i],CH[j],0x102);} }
  { GPOBJ f24=new_font(go,part(24,0)),f16=new_font(go,part(16,0)),p24=new_font(pg,part(24,0)),d64=new_font(df,part(64,0));
  for(h=1;h<6;h++){ map("FG",0,u"FG",d64,AT,ty,h); map("kan",24,u"\u6f22g",f24,AT,ty,h); map("kan",16,u"\u6f22g",f16,AT,ty,h); map("pro",24,u"a b\u3042",p24,AT,pl,h); map("lin",16,u"a\nb",f16,AT,pl,h); map("box",16,u"ab\ncde\n\nf",f16,BOX,pl,h);map("spc",24,u"  a  ",f24,AT,pl,h);map("only",24,u" ",f24,AT,pl,h);}
  }
  GdipSetStringFormatAlign(ce,1);
  { GPOBJ f=new_font(go,part(40,0));
  for(h=1;h<6;h++)for(i=0;i<32;i+=(h==1||h==5)?1:3){ edge("x",i,f,nw,h,20*32+i,10*32,50*32,20*32); edge("y",i,f,nw,h,20*32,10*32+i,50*32,20*32); edge("w",i,f,nw,h,20*32,10*32,50*32+i,20*32); edge("h",i,f,nw,h,20*32,10*32,50*32,20*32+i); edge("c",i,f,ce,h,60*32+i,10*32+i,50*32+i,20*32+i);} }
  GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
