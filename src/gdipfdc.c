/*
 * GdipCreateFontFromDC の測定: DC に選んだ GDI のフォントごとに、できる GDI+ のフォントの族・大きさ・書式・単位を、
 * 同じ LOGFONT を GdipCreateFontFromLogfontA に渡した答えと並べて書く。
 */
#include "gdiplus.h"
#include "gdipfam.h"
#include "gdi.h"
#include "gdipbmp.h"

IMPORT DWORD WINAPI GdipCreateFontFromDC(HDC dc, GPOBJ *made);
IMPORT DWORD WINAPI GdipCreateFontFromLogfontA(HDC dc, const void *logfont, GPOBJ *made);
IMPORT HGDIOBJ WINAPI CreateFontA(int h, int w, int esc, int orient, int weight, DWORD italic, DWORD underline, DWORD strike, DWORD charset, DWORD outprec, DWORD clipprec, DWORD quality, DWORD pitch, const char *face);
IMPORT int WINAPI SetMapMode(HDC dc, int mode);
IMPORT BOOL WINAPI GetTextMetricsA(HDC dc, void *metrics);

static void font_of(DWORD status, GPOBJ font) {
    say_status(status);
    say(font == (GPOBJ)UNSET ? " unset" : font == NULL ? " null" : " made");
    if (status == 0) {
        GPOBJ family = NULL;
        REAL size = 0;
        int style = -1, unit = -1, i;
        U16 name[32];
        DWORD word;
        GdipGetFontSize(font, &size);
        GdipGetFontStyle(font, &style);
        GdipGetFontUnit(font, &unit);
        word = *(DWORD *)&size;
        say_words(&word, 1);
        say_words((DWORD *)&style, 1);
        say_words((DWORD *)&unit, 1);
        GdipGetFamily(font, &family);
        GdipGetFamilyName(family, name, 0);
        say(" ");
        for (i = 0; i < 32 && name[i] != 0; i++) {
            char c[2] = {(char)name[i], 0};
            say(c);
        }
        GdipDeleteFontFamily(family);
        GdipDeleteFont(font);
    }
}

static void selected(const char *name, HDC dc, HGDIOBJ font) {
    static unsigned char log[60];
    GPOBJ made = (GPOBJ)UNSET, other = (GPOBJ)UNSET;
    HGDIOBJ old = SelectObject(dc, font);
    DWORD status;
    int got = GetObjectA(font, sizeof log, log);
    say(name);
    say("=");
    SetLastError(MARK);
    status = GdipCreateFontFromDC(dc, &made);
    font_of(status, made);
    say(" log=");
    say_dec((DWORD)got);
    SetLastError(MARK);
    status = GdipCreateFontFromLogfontA(dc, log, &other);
    font_of(status, other);
    end_line();
    SelectObject(dc, old);
}

static void made(HDC dc, const char *name, int h, int w, int weight, DWORD italic, DWORD underline, DWORD strike, DWORD charset, const char *face) {
    HGDIOBJ font = CreateFontA(h, w, 0, 0, weight, italic, underline, strike, charset, 0, 0, 0, 0, face);
    selected(name, dc, font);
    DeleteObject(font);
}

static void cases(HDC dc) {
    static const int HEIGHTS[] = {-1, -2, -3, -8, -11, -12, -13, -16, -40, 0, 3, 12, 16, 24, 40};
    static const char *const FACES[] = {"Arial", "Tahoma", "MS Sans Serif", "Microsoft Sans Serif", "MS UI Gothic", "System", "Terminal", "Courier", "NoSuchFace", ""};
    int i;
    for (i = 0; i < 15; i++) {
        say_dec((DWORD)i);
        made(dc, ".tahoma", HEIGHTS[i], 0, 400, 0, 0, 0, 1, "Tahoma");
        say_dec((DWORD)i);
        made(dc, ".arial", HEIGHTS[i], 0, 400, 0, 0, 0, 1, "Arial");
        say_dec((DWORD)i);
        made(dc, ".mss", HEIGHTS[i], 0, 400, 0, 0, 0, 1, "MS Sans Serif");
    }
    for (i = 0; i < 10; i++) {
        say_dec((DWORD)i);
        made(dc, ".face", -16, 0, 400, 0, 0, 0, 1, FACES[i]);
    }
    made(dc, "bold", -16, 0, 700, 0, 0, 0, 1, "Arial");
    made(dc, "w500", -16, 0, 500, 0, 0, 0, 1, "Arial");
    made(dc, "w600", -16, 0, 600, 0, 0, 0, 1, "Arial");
    made(dc, "italic", -16, 0, 400, 1, 0, 0, 1, "Tahoma");
    made(dc, "under", -16, 0, 400, 0, 1, 0, 1, "Tahoma");
    made(dc, "strike", -16, 0, 400, 0, 0, 1, 1, "Tahoma");
    made(dc, "wide", -16, 9, 400, 0, 0, 0, 1, "Arial");
    made(dc, "ansi", -16, 0, 400, 0, 0, 0, 0, "Arial");
    made(dc, "sjis", -16, 0, 400, 0, 0, 0, 128, "Arial");
    selected("stock.system", dc, GetStockObject(13));
    selected("stock.gui", dc, GetStockObject(17));
    selected("stock.oem", dc, GetStockObject(10));
    selected("stock.ansi_var", dc, GetStockObject(12));
    selected("stock.ansi_fixed", dc, GetStockObject(11));
}

static void refusals(const char *when, HDC dc) {
    GPOBJ font = (GPOBJ)UNSET;
    DWORD status;
    say(when);
    say(".null=");
    SetLastError(MARK);
    status = GdipCreateFontFromDC(NULL, &font);
    say_status(status);
    say(font == (GPOBJ)UNSET ? " unset" : font == NULL ? " null" : " made");
    say(" junk=");
    font = (GPOBJ)UNSET;
    SetLastError(MARK);
    status = GdipCreateFontFromDC((HDC)0x1234, &font);
    say_status(status);
    say(font == (GPOBJ)UNSET ? " unset" : font == NULL ? " null" : " made");
    say(" brush=");
    font = (GPOBJ)UNSET;
    SetLastError(MARK);
    status = GdipCreateFontFromDC((HDC)GetStockObject(0), &font);
    say_status(status);
    say(font == (GPOBJ)UNSET ? " unset" : font == NULL ? " null" : " made");
    say(" noout=");
    SetLastError(MARK);
    say_status(GdipCreateFontFromDC(dc, NULL));
    end_line();
}

void entry(void) {
    DWORD token;
    HDC dc = CreateCompatibleDC(NULL), screen;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    refusals("stopped", dc);
    token = gp_start();
    refusals("started", dc);
    SetLastError(MARK);
    {
        GPOBJ font = (GPOBJ)UNSET;
        say("default=");
        font_of(GdipCreateFontFromDC(dc, &font), font);
        end_line();
    }
    cases(dc);
    SetMapMode(dc, 6);
    made(dc, "twips", -320, 0, 400, 0, 0, 0, 1, "Tahoma");
    DeleteDC(dc);
    GdiplusShutdown(token);
    gp_flush();
    ExitProcess(42);
}
