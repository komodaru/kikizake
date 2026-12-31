#include "gdiplus.h"
#include "gdipfam.h"
IMPORT long WINAPI RegOpenKeyExW(void *key, const U16 *sub, DWORD options, DWORD access, void **out);
IMPORT long WINAPI RegQueryValueExW(void *key, const U16 *name, DWORD *reserved, DWORD *type, void *data, DWORD *size);
static U16 data[2048];
void entry(void) {
    static const U16 *NAMES[5] = {u"Microsoft Sans Serif", u"Segoe UI Symbol", u"Verdana", u"Segoe UI", u"MS Gothic"};
    void *key = 0;
    int i; DWORD k;
    out = GetStdHandle(STD_OUTPUT_HANDLE);
    RegOpenKeyExW((void *)0x80000002, u"SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\FontLink\\SystemLink", 0, 0x20019, &key);
    for (i = 0; i < 5; i++) {
        DWORD size = sizeof data, type = 0;
        long st = RegQueryValueExW(key, NAMES[i], 0, &type, data, &size);
        say("link "); say_hex((DWORD)i); say(" "); say_hex((DWORD)st); say(" ");
        if (st == 0) for (k = 0; k < size / 2; k++) { char c[2] = {data[k] ? (char)data[k] : '|', 0}; say(c); }
        end_line();
    }
    gp_flush();
    ExitProcess(42);
}
