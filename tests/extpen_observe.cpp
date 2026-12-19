#include <windows.h>
#include <cstdio>
#include <cstring>

namespace {
constexpr LONG width = 64;
constexpr LONG height = 16;

bool selected(HGDIOBJ previous) {
    return previous && previous != HGDI_ERROR;
}

bool observe(const char *label, DWORD style) {
    HDC dc = CreateCompatibleDC(nullptr);
    if (!dc) return false;
    BITMAPINFO info{};
    info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    info.bmiHeader.biWidth = width;
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    void *raw = nullptr;
    HBITMAP bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &raw, nullptr, 0);
    HGDIOBJ old_bitmap = bitmap && raw ? SelectObject(dc, bitmap) : nullptr;
    if (!selected(old_bitmap)) {
        DeleteDC(dc);
        if (bitmap) DeleteObject(bitmap);
        return false;
    }
    std::memset(raw, 0, width * height * sizeof(DWORD));
    const bool settings = SetBkMode(dc, TRANSPARENT) != 0 && SetROP2(dc, R2_COPYPEN) != 0;
    const LOGBRUSH brush{BS_SOLID, RGB(255, 255, 255), 0};
    HPEN pen = settings ? ExtCreatePen(style, 3, &brush, 0, nullptr) : nullptr;
    HGDIOBJ old_pen = pen ? SelectObject(dc, pen) : nullptr;
    const bool picked = selected(old_pen);
    const bool moved = picked && MoveToEx(dc, 4, 8, nullptr);
    const bool drawn = moved && LineTo(dc, 60, 8);
    const bool flushed = drawn && GdiFlush();
    char row[width + 1]{};
    bool color_ok = true;
    if (flushed) {
        const auto *pixels = static_cast<const DWORD *>(raw) + 8 * width;
        for (LONG x = 0; x < width; ++x) {
            const DWORD rgb = pixels[x] & 0x00ffffffUL;
            if (rgb != 0 && rgb != 0x00ffffffUL) color_ok = false;
            row[x] = rgb ? '1' : '0';
        }
    }
    const bool restored_pen = !picked || SelectObject(dc, old_pen) == pen;
    const bool restored_bitmap = SelectObject(dc, old_bitmap) == bitmap;
    const bool dc_deleted = DeleteDC(dc) != FALSE;
    const bool pen_deleted = !pen || DeleteObject(pen) != FALSE;
    const bool bitmap_deleted = DeleteObject(bitmap) != FALSE;
    if (!settings || !color_ok || !restored_pen || !restored_bitmap ||
        !dc_deleted || !pen_deleted || !bitmap_deleted) return false;

    std::printf("%s %u%u%u%u%u %s\n", label,
        unsigned(pen != nullptr), unsigned(picked), unsigned(moved),
        unsigned(drawn), unsigned(flushed), flushed ? row : "-");
    return true;
}
}

int main() {
    std::printf("extpen-observation-v1 %u\n", unsigned(sizeof(void *) * 8));
    constexpr DWORD common = PS_GEOMETRIC | PS_ENDCAP_FLAT | PS_JOIN_ROUND;
    if (!observe("solid", common | PS_SOLID) || !observe("dash", common | PS_DASH)) return 2;
    std::puts("done");
    return 0;
}
