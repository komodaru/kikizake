// Valid in-bounds PlgBlt inputs: compare 24-bit and 32-bit source DIBs
// filled with the same colors. Do not infer support outside this fixture.
#include <windows.h>
#include <array>
#include <cstdint>
#include <cstdio>
#include <cstring>

struct Dib {
    HDC dc = nullptr;
    HBITMAP bitmap = nullptr;
    HGDIOBJ old = nullptr;
    unsigned char* bits = nullptr;

    Dib() = default;
    Dib(const Dib&) = delete;
    Dib& operator=(const Dib&) = delete;

    bool make(HDC display, int width, int height, WORD bpp) {
        BITMAPINFO bi{};
        bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        bi.bmiHeader.biWidth = width;
        bi.bmiHeader.biHeight = -height;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = bpp;
        bi.bmiHeader.biCompression = BI_RGB;
        void* data = nullptr;
        dc = CreateCompatibleDC(display);
        if (!dc) return false;
        bitmap = CreateDIBSection(display, &bi, DIB_RGB_COLORS, &data, nullptr, 0);
        bits = static_cast<unsigned char*>(data);
        if (!bitmap || !bits) return false;
        old = SelectObject(dc, bitmap);
        return old && old != HGDI_ERROR;
    }

    ~Dib() {
        if (old && old != HGDI_ERROR) SelectObject(dc, old);
        if (bitmap) DeleteObject(bitmap);
        if (dc) DeleteDC(dc);
    }
};

int main() {
    Dib src24, src32, dst24, dst32;
    HDC display = GetDC(nullptr);
    if (!display) return 1;
    bool setup = src24.make(display, 2, 2, 24) && src32.make(display, 2, 2, 32) &&
                 dst24.make(display, 8, 8, 32) && dst32.make(display, 8, 8, 32);
    ReleaseDC(nullptr, display);
    if (!setup) return 2;
    // Both source strides are 8 bytes; initialize unused bytes too.
    const unsigned char packed24[16] = {0,0,255, 0,255,0, 0,0, 255,0,0, 32,64,96, 0,0};
    const unsigned char packed32[16] = {0,0,255,0, 0,255,0,0, 255,0,0,0, 32,64,96,0};
    std::memcpy(src24.bits, packed24, sizeof(packed24));
    std::memcpy(src32.bits, packed32, sizeof(packed32));
    std::memset(dst24.bits, 0x5a, 8 * 8 * 4);
    std::memset(dst32.bits, 0x5a, 8 * 8 * 4);

    const POINT points[3] = {{2, 2}, {5, 2}, {1, 5}};
    const bool r24 = PlgBlt(dst24.dc, points, src24.dc, 0, 0, 2, 2, nullptr, 0, 0) != 0;
    const bool r32 = PlgBlt(dst32.dc, points, src32.dc, 0, 0, 2, 2, nullptr, 0, 0) != 0;
    if (!GdiFlush()) return 3;
    std::array<std::uint32_t,64> a{}, b{};
    std::memcpy(a.data(), dst24.bits, sizeof(a));
    std::memcpy(b.data(), dst32.bits, sizeof(b));
    int changed24 = 0, changed32 = 0, unequalRgb = 0;
    for (std::size_t i = 0; i < a.size(); ++i) {
        a[i] &= 0xffffffu;
        b[i] &= 0xffffffu;
        changed24 += a[i] != 0x5a5a5au;
        changed32 += b[i] != 0x5a5a5au;
        unequalRgb += a[i] != b[i];
    }
    std::printf("PLGBLT_CONTROL r32=%d changed32=%d\n", r32, changed32);
    std::printf("PLGBLT_CROSS r24=%d changed24=%d unequal_rgb=%d\n", r24, changed24, unequalRgb);
    for (std::size_t y = 0; y < 8; ++y) {
        std::printf("PLGBLT_ROW %zu 24", y);
        for (std::size_t x = 0; x < 8; ++x) std::printf(" %06x", static_cast<unsigned>(a[y*8+x]));
        std::printf(" | 32");
        for (std::size_t x = 0; x < 8; ++x) std::printf(" %06x", static_cast<unsigned>(b[y*8+x]));
        std::printf("\n");
    }
    // Require the matched-format control and untouched corners. Cross-format
    // outputs are observations, not presumed successes or exact matches.
    return r32 && changed32 > 0 && a.front() == 0x5a5a5au && a.back() == 0x5a5a5au &&
           b.front() == 0x5a5a5au && b.back() == 0x5a5a5au ? 0 : 4;
}
