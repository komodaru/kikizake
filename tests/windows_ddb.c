/* Native x86 regression for #657. Only memory DCs, no pixel reads. */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "line %d: %s\n", __LINE__, #expr); exit(1); \
} } while (0)

static void blocked(HDC dc, HGDIOBJ bitmap, HGDIOBJ expected) {
    SetLastError(0x12345678);
    CHECK(SelectObject(dc, bitmap) == NULL);
    CHECK(GetLastError() == 0x12345678);
    CHECK(GetCurrentObject(dc, OBJ_BITMAP) == expected);
}

enum path { RELEASE, RESTORE, DESTROY };

static void transfer(int w, int h, DWORD bits, DWORD other, enum path path) {
    HDC a = CreateCompatibleDC(NULL), b = CreateCompatibleDC(NULL);
    CHECK(a && b && a != b);
    HGDIOBJ sa = GetCurrentObject(a, OBJ_BITMAP);
    HGDIOBJ sb = GetCurrentObject(b, OBJ_BITMAP);
    HBITMAP x = CreateBitmap(w, h, 1, bits, NULL);
    HBITMAP y = other ? CreateBitmap(3, 2, 1, other, NULL) : NULL;
    CHECK(sa && sb && x && (!other || y));
    HGDIOBJ before = sb;
    if (y) {
        CHECK(SelectObject(b, y) == sb);
        before = y;
    }
    CHECK(SelectObject(a, x) == sa);
    CHECK(SelectObject(a, x) == x);
    if (!w || !h) {
        /* An empty dimension yields the shared default, unlike explicit 1x1. */
        CHECK(x == sa && x == sb);
        CHECK(SelectObject(b, x) == before);
        CHECK(GetCurrentObject(b, OBJ_BITMAP) == x);
    } else {
        CHECK(x != sa && x != sb);
        blocked(b, x, before);
        CHECK(GetCurrentObject(a, OBJ_BITMAP) == x);
        if (path == RESTORE) {
            CHECK(SaveDC(a) > 0);
            CHECK(SelectObject(a, sa) == x);
            blocked(b, x, before);
            CHECK(GetCurrentObject(a, OBJ_BITMAP) == sa);
            CHECK(RestoreDC(a, -1));
            blocked(b, x, before);
            CHECK(GetCurrentObject(a, OBJ_BITMAP) == x);
        }
        if (path == DESTROY) {
            CHECK(DeleteDC(a));
            a = NULL;
        } else {
            CHECK(SelectObject(a, sa) == x);
        }
        CHECK(SelectObject(b, x) == before);
        if (a) blocked(a, x, sa);
        CHECK(GetCurrentObject(b, OBJ_BITMAP) == x);
        CHECK(SelectObject(b, before) == x);
        if (a) CHECK(SelectObject(a, x) == sa);
    }
    if (a) CHECK(DeleteDC(a));
    CHECK(DeleteDC(b));
    if (y) CHECK(DeleteObject(y));
    CHECK(DeleteObject(x));
}

int main(void) {
    const DWORD other[] = {0, 1, 32};
    const enum path paths[] = {RELEASE, RESTORE, DESTROY};
    printf("ACP %u\n", GetACP());
    for (size_t i = 0; i < sizeof other / sizeof other[0]; ++i) {
        for (size_t j = 0; j < sizeof paths / sizeof paths[0]; ++j) {
            transfer(1, 1, 1, other[i], paths[j]);
            transfer(9, 5, 1, other[i], paths[j]);
            transfer(9, 5, 32, other[i], paths[j]);
        }
        transfer(0, 5, 32, other[i], RELEASE);
        transfer(9, 0, 32, other[i], RELEASE);
    }
    puts("33 DDB selection cases passed");
    return 0;
}
