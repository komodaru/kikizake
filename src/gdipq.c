#include "gdippgrad.h"
void entry(void) {
    static const DWORD C[3] = {1, 2, 3};
    static const REAL P[3] = {0, 0x3f000000, ONE};
    REAL a[4] = {UNSET,UNSET,UNSET,UNSET}, b[4] = {UNSET,UNSET,UNSET,UNSET};
    GPOBJ brush; DWORD token; int n;
    out = GetStdHandle(STD_OUTPUT_HANDLE); SetLastError(MARK); token = gp_start(); (void)token; blends; sigmas;
    brush = plain();
    refused("one.null_at", GdipSetPathGradientPresetBlend(brush, C, NULL, 1));
    refused("one.null_from", GdipSetPathGradientPresetBlend(brush, NULL, P, 1));
    refused("neg.null_at", GdipSetPathGradientPresetBlend(brush, C, NULL, -1));
    refused("set", GdipSetPathGradientPresetBlend(brush, C, P, 3));
    for (n = 1; n < 5; n++) { brush = plain(); GdipSetPathGradientPresetBlend(brush, C, P, 3);
      refused("factors", GdipGetPathGradientBlend(brush, a, b, n)); say_words(a, 4); say_words(b, 4); end_line(); }
    gp_flush(); ExitProcess(42);
}
