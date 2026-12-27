#include <array>
#include <cstdio>
#include <cstring>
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
int main(int argc, char **argv) {
    bool sweep = argc == 2 && std::strcmp(argv[1], "--colors") == 0;
    bool levels = argc == 2 && std::strcmp(argv[1], "--levels") == 0;
    if (argc != 1 && !sweep && !levels)
        return 2;
    std::map<std::array<int, 5>, DWORD> samples;
    IDWriteFactory *dw;
    CHECK(DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED, __uuidof(IDWriteFactory), (IUnknown **)&dw));
    WCHAR path[MAX_PATH];
    DWORD length = GetFullPathNameW(levels ? L"triangle.ttf" : L"fixture.ttf", MAX_PATH, path, nullptr);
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
    // First all adjacent byte midpoints at two opacities, then
    // independent color, alpha and opacity on a 1/256 grid.
    constexpr int count = 510 + 128;
    struct Input {
        D2D1_COLOR_F ink;
        float opacity;
        DWORD background;
    };
    Input inputs[count];
    unsigned state = 0x1256;
    auto next = [&]() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        return state;
    };
    auto unit = [&]() { return (next() % 257) / 256.f; };
    for (int i = 0; i < 510; ++i) {
        int n = i % 255;
        inputs[i] = {{(n + .5f) / 255.f, (254 - n + .5f) / 255.f, .3f, 1},
                     i < 255 ? 1.f : .5f, next() & 0xffffff};
    }
    state = 0x1256;
    for (int i = 510; i < count; ++i)
        inputs[i] = {{unit(), unit(), unit(), unit()}, unit(), next() & 0xffffff};
    if (levels) {
        UINT16 glyph = 1;
        FLOAT advance = 24;
        DWRITE_GLYPH_OFFSET offset = {};
        DWRITE_GLYPH_RUN run = {face, 32, 1, &glyph, &advance, &offset, FALSE, 0};
        ID2D1SolidColorBrush *brush;
        CHECK(rt->CreateSolidColorBrush(D2D1::ColorF(0xffffff), &brush));
        for (int i = 0; i < 257 + 1001; ++i) {
            int denominator = i < 257 ? 256 : 1000;
            int c = i < 257 ? i : i - 257;
            params->Release();
            CHECK(dw->CreateCustomRenderingParams(1, 0, float(c) / denominator, DWRITE_PIXEL_GEOMETRY_RGB,
                                                  DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC, &params));
            rt->SetTextRenderingParams(params);
            rt->BeginDraw();
            rt->Clear(D2D1::ColorF(0));
            rt->DrawGlyphRun({6, 32}, &run, brush);
            CHECK(rt->EndDraw());
            if (!GdiFlush())
                return 2;
            printf("%d %d", denominator, c);
            for (int y = 20; y < 26; ++y) {
                int edge = 6 + (31 - y) * 5 / 6;
                for (int x = edge - 1; x <= edge + 1; ++x)
                    printf(" %06lx", static_cast<DWORD *>(bits)[48 * y + x] & 0xffffff);
            }
            puts("");
        }
        brush->Release();
    }
    for (UINT16 glyph = 1; !levels && glyph < face->GetGlyphCount() && glyph <= (sweep ? 2 : 5); glyph++)
        for (int pos = 0; pos < (sweep ? 1 : 6); pos++) {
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
            for (int o = 0; o < (sweep ? 1 : 4); o++)
                for (int c = 0; c < (sweep ? count : 5); c++) {
                    ID2D1SolidColorBrush *brush;
                    CHECK(rt->CreateSolidColorBrush(sweep ? inputs[c].ink : colors[c], &brush));
                    brush->SetOpacity(sweep ? inputs[c].opacity : opacity[o]);
                    rt->BeginDraw();
                    rt->Clear(D2D1::ColorF(sweep ? inputs[c].background : 0x33661a));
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
    if (levels)
        return 0;
    if (samples.empty())
        return 4;
    if (sweep) {
        for (int i = 0; i < count; ++i) {
            printf("%d %06lx", i, inputs[i].background);
            for (auto m : {std::array<int, 3>{92, 92, 92}, {213, 128, 43}, {227, 227, 227}, {255, 255, 255}}) {
                auto it = samples.find({0, i, m[0], m[1], m[2]});
                if (it == samples.end())
                    return 5;
                printf(" %06lx", it->second);
            }
            puts("");
        }
        return 0;
    }
    for (const auto &[key, value] : samples) {
        auto [opacity, ink, r, g, b] = key;
        printf("%d %d %d %d %d %06lx\n", opacity, ink, r, g, b, value);
    }
}
