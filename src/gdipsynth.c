#include "gdipxd.h"
void entry(void) {
    static const U16 name[] = u"MS Gothic";
    static const U16 *const text[] = {u"A", u"\u6f22", u"Wg"};
    static const int size[] = {12, 16, 24, 32, 48, 80};
    GPOBJ family, font;
    DWORD token = gp_start();
    int s, k, style, hint;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    GdipCreateFontFamilyFromName(name, NULL, &family);
    open_canvas(0x26200a);
    GdipCreateSolidFill(0xff000000u, &brush);
    for (s = 0; s < 6; s++) {
        for (style = 0; style < 4; style++) {
            REAL at[4] = {0x41200000, 0x41200000, 0, 0}, box[4] = {0, 0, 0, 0};
            GdipCreateFont(family, part(size[s], 0), style, 2, &font);
            for (k = 0; k < 3; k++) {
                GdipMeasureString(graphics, text[k], -1, font, at, NULL, box, NULL, NULL);
                say("m ");
                say_dec(size[s]);
                say(" ");
                say_dec(style);
                say(" ");
                say_dec(k);
                say(" w=");
                say_hex(*(DWORD *)&box[2]);
                say(" h=");
                say_hex(*(DWORD *)&box[3]);
                end_line();
                for (hint = 1; hint <= 5; hint++) {
                    blank(0xffffffffu);
                    GdipSetTextRenderingHint(graphics, hint);
                    GdipDrawString(graphics, text[k], -1, font, at, NULL, brush);
                    say("d ");
                    say_dec(size[s]);
                    say(" ");
                    say_dec(style);
                    say(" ");
                    say_dec(k);
                    say(" ");
                    say_dec(hint);
                    dump(0xffffffffu, hint == 5);
                }
                gp_flush();
            }
            GdipDeleteFont(font);
        }
    }
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
