#include <array>
#include <cstdio>
#include <d2d1.h>
#include <dwrite.h>
#include <map>
#include <windows.h>
#define CHECK(x)                                                                                                  \
    do {                                                                                                          \
        HRESULT hr = (x);                                                                                         \
        if (FAILED(hr)) {                                                                                         \
            fprintf(stderr, "line %d hr %08lx\n", __LINE__, hr);                                                  \
            return 1;                                                                                             \
        }                                                                                                         \
    } while (0)
// Run in a directory with fixture.ttf from the face-0 dwfont line in cases/dwrite.txt.
// Each row reports the measured RGB result for one opacity, ink and RGB coverage.
int main() {
    std::map<std::array<int, 5>, DWORD> samples;
    IDWriteFactory *dw;
    CHECK(DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED, __uuidof(IDWriteFactory), (IUnknown **)&dw));
    WCHAR path[MAX_PATH];
    DWORD length = GetFullPathNameW(L"fixture.ttf", MAX_PATH, path, nullptr);
    if (!length || length >= MAX_PATH)
        return 2;
    IDWriteFontFile *file;
    CHECK(dw->CreateFontFileReference(path, nullptr, &file));
    IDWriteFontFace *face;
    CHECK(dw->CreateFontFace(DWRITE_FONT_FACE_TYPE_TRUETYPE, 1, &file, 0, DWRITE_FONT_SIMULATIONS_NONE, &face));
    ID2D1Factory *factory;
    CHECK(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, &factory));
    ID2D1DCRenderTarget *rt;
    auto props = D2D1::RenderTargetProperties(
        D2D1_RENDER_TARGET_TYPE_SOFTWARE, D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_IGNORE),
        96, 96);
    CHECK(factory->CreateDCRenderTarget(&props, &rt));
    HDC dc = CreateCompatibleDC(nullptr);
    BITMAPINFO bi = {};
    bi.bmiHeader = {sizeof(BITMAPINFOHEADER), 48, -48, 1, 32, BI_RGB, 0, 0, 0, 0, 0};
    void *bits;
    HBITMAP map = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &bits, nullptr, 0);
    if (!map)
        return 2;
    auto old = SelectObject(dc, map);
    if (!old || old == HGDI_ERROR)
        return 2;
    RECT box = {0, 0, 48, 48};
    CHECK(rt->BindDC(dc, &box));
    IDWriteRenderingParams *params;
    CHECK(dw->CreateCustomRenderingParams(1.8f, 0.5f, 1, DWRITE_PIXEL_GEOMETRY_RGB,
                                          DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, &params));
    rt->SetTextRenderingParams(params);
    rt->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);
    D2D1_COLOR_F colors[] = {
        {0, 0, 0, 1}, {1, 1, 1, 1}, {.9f, .3f, .1f, 1}, {.1f, .6f, .8f, .7f}, {.5f, .5f, .5f, .25f}};
    for (UINT16 glyph = 1; glyph < face->GetGlyphCount() && glyph <= 5; glyph++)
        for (int pos = 0; pos < 6; pos++) {
            FLOAT adv = 24;
            DWRITE_GLYPH_OFFSET off = {};
            DWRITE_GLYPH_RUN run = {face, 23, 1, &glyph, &adv, &off, FALSE, 0};
            float x = 6 + pos / 6.f, y = 32 + pos / 5.f;
            IDWriteGlyphRunAnalysis *a;
            CHECK(dw->CreateGlyphRunAnalysis(&run, 1, nullptr, DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC,
                                             DWRITE_MEASURING_MODE_NATURAL, x, y, &a));
            BYTE mask[48 * 48 * 3] = {};
            CHECK(a->CreateAlphaTexture(DWRITE_TEXTURE_CLEARTYPE_3x1, &box, mask, sizeof(mask)));
            a->Release();
            float opacity[] = {1, .5f, .375f, .8f};
            for (int o = 0; o < 4; o++)
                for (int c = 0; c < 5; c++) {
                    ID2D1SolidColorBrush *brush;
                    CHECK(rt->CreateSolidColorBrush(colors[c], &brush));
                    brush->SetOpacity(opacity[o]);
                    rt->BeginDraw();
                    rt->Clear(D2D1::ColorF(0x33661a));
                    rt->DrawGlyphRun({x, y}, &run, brush);
                    CHECK(rt->EndDraw());
                    if (!GdiFlush())
                        return 2;
                    brush->Release();
                    for (int j = 0; j < 48 * 48; j++) {
                        auto v = ((DWORD *)bits)[j] & 0xffffff;
                        auto m = mask + j * 3;
                        auto pair = samples.emplace(std::array<int, 5>{o, c, m[0], m[1], m[2]}, v);
                        if (!pair.second && pair.first->second != v)
                            return 3;
                    }
                }
        }
    rt->Release();
    SelectObject(dc, old);
    DeleteObject(map);
    DeleteDC(dc);
    params->Release();
    factory->Release();
    face->Release();
    file->Release();
    dw->Release();
    if (samples.empty())
        return 4;
    for (const auto &[key, value] : samples) {
        auto [opacity, ink, r, g, b] = key;
        printf("%d %d %d %d %d %06lx\n", opacity, ink, r, g, b, value);
    }
}
