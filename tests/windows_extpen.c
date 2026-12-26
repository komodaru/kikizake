/* Each row gives a DWORD width and the accepted style masks for cosmetic,
 * geometric round/square, and geometric flat pens. No style array. */
#include <windows.h>
#include <stdio.h>

static int check(DWORD style, DWORD width, int accepted) {
    LOGBRUSH brush = { BS_SOLID, 0x123456, 0 };
    SetLastError(0x1234);
    HPEN pen = ExtCreatePen(style, width, &brush, 0, NULL);
    DWORD error = GetLastError();
    if (!pen) return !accepted && error == ERROR_INVALID_PARAMETER;
    int ok = accepted && error == 0x1234;
    if ((style & PS_STYLE_MASK) == PS_NULL) {
        LOGPEN p;
        ok = ok && GetObjectType(pen) == OBJ_PEN &&
            GetObjectA(pen, sizeof p, &p) == 16 && p.lopnStyle == PS_NULL && p.lopnWidth.x == 1;
    } else {
        EXTLOGPEN p;
        DWORD magnitude = width > 0x7fffffffUL ? (~width + 1UL) : width;
        ok = ok && GetObjectType(pen) == OBJ_EXTPEN &&
            GetObjectA(pen, sizeof p, &p) == 24 && p.elpPenStyle == style &&
            p.elpWidth == magnitude && p.elpNumEntries == 0;
    }
    return DeleteObject(pen) && ok;
}

int main(void) {
    DWORD width, cosmetic, round_square, flat;
    unsigned rows = 0;
    while (scanf_s("%lx%lx%lx%lx", &width, &cosmetic, &round_square, &flat) == 4) {
        ++rows;
        for (DWORD type = 0; type <= 2; ++type)
        for (DWORD cap = 0; cap <= 3; ++cap)
        for (DWORD join = 0; join <= 3; ++join)
        for (DWORD kind = 0; kind < 16; ++kind) {
            DWORD style = (type << 16) | (join << 12) | (cap << 8) | kind;
            DWORD mask = type == 0 ? cosmetic : cap == 2 ? flat : round_square;
            if (type == 2 || cap == 3 || join == 3) mask = 1UL << PS_NULL;
            if (!check(style, width, (mask & (1UL << kind)) != 0)) {
                fprintf(stderr, "ExtCreatePen style=%lx width=%lx mask=%lx\n", style, width, mask);
                return 1;
            }
        }
    }
    printf("ExtCreatePen: %u rows of 768 calls\n", rows);
    return rows == 33 && feof(stdin) ? 0 : 1;
}
