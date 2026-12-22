#include "gdiplus.h"
#include "gdipbmp.h"
IMPORT DWORD WINAPI GdipCloneImage(GPOBJ image, GPOBJ *made);
static PIXEL_BYTE given[256];
static int limit(int which, int fixed, DWORD format) {
    unsigned lo = 0, hi = 0x7fffffff;
    while (lo + 1 < hi) {
        unsigned mid = lo + (hi - lo) / 2; GPOBJ image = NULL; DWORD s;
        s = which ? GdipCreateBitmapFromScan0(fixed, (int)mid, 0, format, NULL, &image) : GdipCreateBitmapFromScan0((int)mid, fixed, 0, format, NULL, &image);
        if (s == 0) { lo = mid; GdipDisposeImage(image); } else hi = mid;
    }
    return (int)lo;
}
static void sep(const char *name, int op) {
    static const int BAD[4] = {0,0,9,9}, GOOD[4] = {0,0,1,1};
    GPOBJ image = NULL, copy = NULL; BITMAPDATA d = {0,0,0,0,NULL,0}; DWORD c = 0; int i;
    for (i = 0; i < 256; i++) given[i] = 5;
    GdipCreateBitmapFromScan0(3, 3, 16, op >= 20 ? 0x00030803 : ARGB, given, &image); GdipCloneImage(image, &copy);
    SetLastError(MARK);
    say(name); say(" ");
    switch (op % 20) {
    case 0: break;
    case 1: say_status(GdipBitmapGetPixel(image, 0, 0, &c)); break;
    case 2: say_status(GdipBitmapGetPixel(image, 9, 0, &c)); break;
    case 3: say_status(GdipBitmapSetPixel(image, 9, 0, 0)); break;
    case 4: say_status(GdipBitmapLockBits(image, BAD, 1, ARGB, &d)); break;
    case 5: say_status(GdipBitmapLockBits(image, GOOD, 1, 0, &d)); break;
    case 6: say_status(GdipBitmapLockBits(image, GOOD, 0x10000, ARGB, &d)); break;
    case 7: say_status(GdipBitmapLockBits(image, GOOD, 1, ARGB, NULL)); break;
    case 8: say_status(GdipBitmapLockBits(image, GOOD, 1, 0x00101004, &d)); break;
    case 9: say_status(GdipBitmapUnlockBits(image, &d)); break;
    case 10: say_status(GdipSetImagePalette(image, given)); break;
    case 11: say_status(GdipBitmapLockBits(image, GOOD, 0, 0x00021808, &d)); say_status(GdipBitmapUnlockBits(image, &d)); break;
    case 12: say_status(GdipBitmapSetPixel(image, 1, 1, 0)); break;
    case 13: say_status(GdipSetImagePalette(image, NULL)); break;
    case 14: { static const DWORD P[3] = {0, 1, 0xff010101}; say_status(GdipSetImagePalette(image, P)); break; }
    }
    given[0] = 0; given[1] = 1; given[2] = 2; given[3] = 0xff;
    GdipBitmapGetPixel(image, 0, 0, &c); say_words(&c, 1);
    GdipBitmapGetPixel(copy, 0, 0, &c); say_words(&c, 1); end_line();
    SetLastError(MARK);
}
void entry(void) {
    DWORD token, n, len, i, pass;
    static const char OPS[] = "rwugsb";
    static const DWORD KIND[4] = {0x00030101, 0x00030803, ARGB, 0x0034400d};
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    token = gp_start();
    { static const int T[9][3]={{0x8000,0xe000,1},{0x8000,0xffff,1},{0x8000,0x10000,1},{0x8000,0x10001,1},{0x8000,0x3800,2},{0x8000,0x4000,2},{0x8000,0x8000,2},{0x2000000,1,0},{0x1ffffff,4,3}};
    for (i=0;i<9;i++){ GPOBJ image=NULL; BITMAPDATA d={0,0,0,0,NULL,0}; say("T "); say_hex(i); say(" "); say_status(GdipCreateBitmapFromScan0(T[i][0],T[i][1],0,KIND[T[i][2]],NULL,&image)); if(image)GdipDisposeImage(image);
      image=NULL; say(" given "); say_status(GdipCreateBitmapFromScan0(T[i][0],T[i][1],16,KIND[T[i][2]],given,&image));  end_line(); gp_flush(); }
    }
    { GPOBJ image = NULL; BITMAPDATA d = {0,0,0,0,NULL,0}, e; 
      static const char *S[8] = {"ururr", "uruurr", "urugrr", "ururuwg", "uruwurs", "rurur", "wuuruww", "urur"}; DWORD c, j; const char *p;
      for (j = 0; j < 8; j++) { image = new_bitmap(3,3,ARGB); say("L ");
        for (p = S[j]; *p; p++) { DWORD s = 0; char t[2]; t[0]=*p; t[1]=0; say(t); switch (*p) {
                case 'r': s = GdipBitmapLockBits(image, NULL, 1, ARGB, &e); if (!s) d = e; break;
                case 'w': s = GdipBitmapLockBits(image, NULL, 2, 0x00021808, &e); if (!s) d = e; break;
                case 'u': s = GdipBitmapUnlockBits(image, &d); break;
                case 'g': s = GdipBitmapGetPixel(image, 0, 0, &c); break;
                case 's': s = GdipBitmapSetPixel(image, 0, 0, 5); break; } say_dec(s); }
        end_line(); GdipDisposeImage(image); }
      /* sharing of the sticky state */
      { GPOBJ a = new_bitmap(3,3,ARGB), b = NULL, k = NULL; DWORD w; 
        say("S "); say_dec(GdipBitmapUnlockBits(a, &d)); GdipCloneImage(a, &b); GdipBitmapSetPixel(b,0,0,1); say_dec(GdipBitmapLockBits(b,NULL,1,ARGB,&d)); say_dec(GdipBitmapGetPixel(b,0,0,&w)); 
        say_dec(GdipBitmapLockBits(a,NULL,1,ARGB,&d)); say_dec(GdipBitmapGetPixel(a,0,0,&w)); end_line();
        a = new_bitmap(3,3,ARGB); b = NULL; GdipCloneImage(a,&b); say("S "); say_dec(GdipBitmapUnlockBits(a, &d)); say_dec(GdipBitmapLockBits(b,NULL,1,ARGB,&d)); say_dec(GdipBitmapGetPixel(b,0,0,&w)); 
        say_dec(GdipBitmapLockBits(a,NULL,1,ARGB,&d)); say_dec(GdipBitmapGetPixel(a,0,0,&w)); end_line();
        /* turned lock + shared: SetPixel on a clone of a turned lock */
        a = new_bitmap(3,3,ARGB); b = NULL; say("S "); say_dec(GdipBitmapLockBits(a,NULL,3,0x00021808,&d)); GdipCloneImage(a,&b); GdipCloneImage(a,&k);
        say_dec(GdipBitmapGetPixel(b,0,0,&w)); say_dec(GdipSetImagePalette(b, given)); say_dec(GdipBitmapSetPixel(b,0,0,1)); say_dec(GdipBitmapGetPixel(b,0,0,&w)); say_dec(GdipBitmapUnlockBits(b,&d)); say_dec(GdipBitmapUnlockBits(k,&d)); say_dec(GdipBitmapUnlockBits(a,&d)); end_line();
      }
    }
    gp_flush();
    { static DWORD P[6] = {0, 3, 0xff112233, 0x80445566, 0x00778899, 0xffffffff}; DWORD j, c;
      for (j = 0; j < 3; j++) { GPOBJ image = new_bitmap(8,1,FORMAT[j]); BITMAPDATA d = {0,0,0,0,NULL,0}, e = {0,0,0,0,NULL,0}; DWORD f=0;
        GdipBitmapLockBits(image,NULL,3,FORMAT[j],&d); for (i=0;i<4;i++) d.scan0[i]=(PIXEL_BYTE)(j==0?0x1b:(j==1?0x12+i*0x3b:i*85)); GdipBitmapUnlockBits(image,&d);
        say("I "); say_dec(GdipSetImagePalette(image,P)); for (i=0;i<8;i++) { c=UNSET; say_dec(GdipBitmapGetPixel(image,(int)i,0,&c)); say_words(&c,1);} 
        say_dec(GdipBitmapLockBits(image,NULL,1,ARGB,&e)); say(" "); say_bytes(e.scan0,32); GdipBitmapUnlockBits(image,&e); end_line(); gp_flush(); }
    }
    GdiplusShutdown(token); gp_flush(); ExitProcess(42);
}
