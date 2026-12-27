// Windows x86, C++17. Build with -municode -ld2d1 -ldwrite -lgdi32 -luuid -lbcrypt.
// Usage: windows_d2d_levels.exe --levels|--zero|--grid|--shear|--edges|--outline|--text-aa|--boundary|--tiny <absolute path to triangle.ttf>
// Decode tests/fixtures/d2d-triangle.hex first. Only that exact input is accepted.
// --shear emits u, v, twice the vertical shear per em, text RGB and fill RGB.
// --edges emits ppem, phase in 1/1024 px, text RGB and fill RGB.
// --outline reports a pair of pixels and a difference count. Other rows end with 18 RRGGBB pixels, except --text-aa (36 on success, none on failure).
#define _WIN32_WINNT 0x0A00
#include <windows.h>
#include <bcrypt.h>
#include <d2d1.h>
#include <dwrite_3.h>
#include <wrl/client.h>
#include <cstdio>
#include <cstring>
#include <cwchar>
#include <fcntl.h>
#include <io.h>
#include <string>

#if !defined(__i386__) && !defined(_M_IX86)
#error This measurement is for Windows x86.
#endif

using Microsoft::WRL::ComPtr;

namespace {
enum class Mode { Levels, Zero, Grid, Shear, Edges, Outline, TextAA, Boundary, Tiny };

void check(HRESULT hr) {
    if (FAILED(hr))
        throw "graphics API failed";
}

// Read once and give DirectWrite the checked buffer, never a second path lookup.
void read_triangle(const wchar_t *path, BYTE (&bytes)[784]) {
    if (!((path[0] >= L'A' && path[0] <= L'Z') || (path[0] >= L'a' && path[0] <= L'z')) ||
        path[1] != L':' || (path[2] != L'\\' && path[2] != L'/'))
        throw "expected an absolute drive path";
    HANDLE file = CreateFileW(path, GENERIC_READ, FILE_SHARE_READ, nullptr, OPEN_EXISTING,
                              FILE_ATTRIBUTE_NORMAL, nullptr);
    if (file == INVALID_HANDLE_VALUE)
        throw "cannot open triangle";
    LARGE_INTEGER size{};
    DWORD count = 0;
    bool ok = GetFileType(file) == FILE_TYPE_DISK && GetFileSizeEx(file, &size) &&
              size.QuadPart == sizeof bytes && ReadFile(file, bytes, sizeof bytes, &count, nullptr) &&
              count == sizeof bytes;
    if (!CloseHandle(file) || !ok)
        throw "invalid triangle file";
    constexpr BYTE expected[] = {
        0x2f,0xd4,0x0d,0x4c,0x92,0xbd,0x67,0xbd,0xb1,0x32,0xef,0x51,0x46,0x23,0x5d,0x67,
        0x8e,0xc0,0x2f,0x33,0xeb,0xb8,0xd9,0xab,0xca,0xd8,0xaf,0x6e,0x4a,0x64,0xbb,0x64
    };
    BYTE digest[32];
    if (BCryptHash(BCRYPT_SHA256_ALG_HANDLE, nullptr, 0, bytes, sizeof bytes, digest, sizeof digest) != 0 ||
        std::memcmp(expected, digest, sizeof digest) != 0)
        throw "triangle fixture digest mismatch";
}

struct Surface {
    HDC dc = nullptr;
    HBITMAP bitmap = nullptr;
    HGDIOBJ old = nullptr;
    void *bits = nullptr;

    ~Surface() {
        if (old && old != HGDI_ERROR)
            SelectObject(dc, old);
        if (bitmap)
            DeleteObject(bitmap);
        if (dc)
            DeleteDC(dc);
    }

    void bind(ID2D1DCRenderTarget *target) {
        dc = CreateCompatibleDC(nullptr);
        if (!dc)
            throw "cannot create DC";
        BITMAPINFO info{};
        info.bmiHeader = {sizeof(BITMAPINFOHEADER), 48, -48, 1, 32, BI_RGB, 0, 0, 0, 0, 0};
        bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &bits, nullptr, 0);
        if (!bitmap || !bits)
            throw "cannot create DIB";
        old = SelectObject(dc, bitmap);
        if (!old || old == HGDI_ERROR)
            throw "cannot select DIB";
        RECT bounds{0, 0, 48, 48};
        check(target->BindDC(dc, &bounds));
    }
};

constexpr D2D1_COLOR_F inks[] = {
    {.9f,.3f,.1f,1}, {.1f,.6f,.8f,.7f}, {.8f,.6f,.2f,1},
    {1,1,1,1}, {0,0,0,1}, {1,0,0,1}, {0,1,0,1}, {0,0,1,1},
    {0,1,1,1}, {1,0,1,1}, {1,1,0,1},
    {.9f,.3f,.1f,1}, {.1f,.6f,.8f,1}, {.8f,.6f,.2f,1}
};

struct Probe {
    IDWriteFactory *dw;
    ID2D1DCRenderTarget *target;
    const DWRITE_GLYPH_RUN &run;
    const DWORD *pixels;
    std::string output;
    int rows = 0;

    void params(DWRITE_PIXEL_GEOMETRY geo, int gamma, int contrast, float level,
                DWRITE_RENDERING_MODE rendering = DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC) {
        ComPtr<IDWriteRenderingParams> p;
        check(dw->CreateCustomRenderingParams(gamma / 10.f, contrast / 10.f, level, geo,
                                              rendering, &p));
        target->SetTextRenderingParams(p.Get());
    }

    void draw(D2D1_COLOR_F color, float opacity, unsigned background) {
        ComPtr<ID2D1SolidColorBrush> brush;
        check(target->CreateSolidColorBrush(color, &brush));
        brush->SetOpacity(opacity);
        target->BeginDraw();
        target->Clear(D2D1::ColorF(background));
        target->DrawGlyphRun({6, 32}, &run, brush.Get(), DWRITE_MEASURING_MODE_NATURAL);
        check(target->EndDraw());
        append_pixels(20);
    }

    void append_pixels(int first_y) {
        if (!GdiFlush())
            throw "cannot flush DIB";
        for (int y = first_y; y < 26; ++y) {
            int edge = 6 + (31 - y) * 5 / 6;
            for (int x = edge - 1; x <= edge + 1; ++x) {
                char pixel[8];
                if (std::snprintf(pixel, sizeof pixel, " %06lx", pixels[48*y+x] & 0xffffffUL) != 7)
                    throw "invalid pixel width";
                output.append(pixel, 7);
            }
        }
        output += '\n';
        ++rows;
    }

    ComPtr<ID2D1Brush> outline_brush(int kind, unsigned ink, float v) {
        ComPtr<ID2D1Brush> result;
        if (kind <= 1) {
            ComPtr<ID2D1SolidColorBrush> solid;
            check(target->CreateSolidColorBrush(D2D1::ColorF(ink, kind == 0 ? v : 1.f), &solid));
            result = solid;
        } else if (kind <= 5) {
            D2D1_GRADIENT_STOP stops[] = {
                {0, D2D1::ColorF(ink)}, {1, D2D1::ColorF(kind <= 3 ? ink : 0x4090c0u)}
            };
            ComPtr<ID2D1GradientStopCollection> colors;
            check(target->CreateGradientStopCollection(stops, 2, &colors));
            if (kind == 2 || kind == 4) {
                ComPtr<ID2D1LinearGradientBrush> linear;
                check(target->CreateLinearGradientBrush(
                    D2D1::LinearGradientBrushProperties({0, 0}, {48, 0}), colors.Get(), &linear));
                result = linear;
            } else {
                ComPtr<ID2D1RadialGradientBrush> radial;
                check(target->CreateRadialGradientBrush(
                    D2D1::RadialGradientBrushProperties({24, 24}, {0, 0}, 24, 24), colors.Get(), &radial));
                result = radial;
            }
        } else {
            DWORD texels[] = {0xff000000u | ink, 0xff4090c0u};
            ComPtr<ID2D1Bitmap> bitmap;
            auto props = D2D1::BitmapProperties(
                D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED));
            check(target->CreateBitmap(D2D1::SizeU(kind == 6 ? 1 : 2, 1), texels, 8, props, &bitmap));
            ComPtr<ID2D1BitmapBrush> tiled;
            check(target->CreateBitmapBrush(bitmap.Get(),
                D2D1::BitmapBrushProperties(D2D1_EXTEND_MODE_WRAP, D2D1_EXTEND_MODE_WRAP), &tiled));
            result = tiled;
        }
        result->SetOpacity(kind == 0 ? 1.f : v);
        return result;
    }

    void shear(ID2D1Factory *factory) {
        params(DWRITE_PIXEL_GEOMETRY_RGB, 10, 0, 0.5f, DWRITE_RENDERING_MODE_OUTLINE);
        target->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_ALIASED);
        target->SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        auto brush = outline_brush(0, 0xffffffu, 1.f);
        ComPtr<ID2D1PathGeometry> path;
        ComPtr<ID2D1GeometrySink> sink;
        check(factory->CreatePathGeometry(&path));
        check(path->Open(&sink));
        check(run.fontFace->GetGlyphRunOutline(run.fontEmSize, run.glyphIndices, run.glyphAdvances,
            run.glyphOffsets, run.glyphCount, FALSE, FALSE, sink.Get()));
        check(sink->Close());
        for (int u : {24, 28, 32, 36, 37}) {
            int column = 6 + u * 5 / 8;
            for (int v : {24, 28, 32, 36, 37}) {
                for (int step = -48; step <= 48; ++step) {
                    // Keep the lower right vertex at (column + 0.5, 32).
                    float slope = step / 64.f;
                    target->SetTransform(D2D1::Matrix3x2F(u/32.f, slope, 0, v/32.f,
                        column + 0.5f - u * 0.625f, 32 - 20 * slope));
                    unsigned sample[2];
                    for (int route : {0, 1}) {
                        target->BeginDraw();
                        target->Clear(D2D1::ColorF(0u));
                        if (route == 0)
                            target->DrawGlyphRun({0, 0}, &run, brush.Get(), DWRITE_MEASURING_MODE_NATURAL);
                        else
                            target->FillGeometry(path.Get(), brush.Get());
                        check(target->EndDraw());
                        if (!GdiFlush())
                            throw "cannot flush DIB";
                        sample[route] = pixels[30 * 48 + column] & 0xffffffUL;
                    }
                    char line[64];
                    int n = std::snprintf(line, sizeof line, "%d %d %d %06x %06x\n",
                        u, v, step, sample[0], sample[1]);
                    if (n < 0 || size_t(n) >= sizeof line)
                        throw "invalid shear row";
                    output.append(line, size_t(n));
                    ++rows;
                }
            }
        }
    }

    void edges(ID2D1Factory *factory) {
        params(DWRITE_PIXEL_GEOMETRY_RGB, 10, 0, 0.5f, DWRITE_RENDERING_MODE_OUTLINE);
        target->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_ALIASED);
        target->SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
        auto brush = outline_brush(0, 0xffffffu, 1.f);
        for (int size = 10; size <= 41; ++size) {
            auto glyph = run;
            glyph.fontEmSize = float(size);
            ComPtr<ID2D1PathGeometry> path;
            ComPtr<ID2D1GeometrySink> sink;
            check(factory->CreatePathGeometry(&path));
            check(path->Open(&sink));
            check(glyph.fontFace->GetGlyphRunOutline(glyph.fontEmSize, glyph.glyphIndices,
                glyph.glyphAdvances, glyph.glyphOffsets, glyph.glyphCount, FALSE, FALSE, sink.Get()));
            check(sink->Close());
            // The triangle's vertical edge is 640/1024 em from the origin.
            int column = 6 + size * 5 / 8;
            for (int k = 0; k < 1024; ++k) {
                float x = float(column) - size * 0.625f + k / 1024.f;
                auto move = D2D1::Matrix3x2F::Translation(x, 32);
                ComPtr<ID2D1TransformedGeometry> placed;
                check(factory->CreateTransformedGeometry(path.Get(), &move, &placed));
                unsigned sample[2];
                for (int route : {0, 1}) {
                    target->BeginDraw();
                    target->Clear(D2D1::ColorF(0u));
                    if (route == 0)
                        target->DrawGlyphRun({x, 32}, &glyph, brush.Get(), DWRITE_MEASURING_MODE_NATURAL);
                    else
                        target->FillGeometry(placed.Get(), brush.Get());
                    check(target->EndDraw());
                    if (!GdiFlush())
                        throw "cannot flush DIB";
                    sample[route] = pixels[30 * 48 + column] & 0xffffffUL;
                }
                char line[64];
                int n = std::snprintf(line, sizeof line, "%d %d %06x %06x\n", size, k, sample[0], sample[1]);
                if (n < 0 || size_t(n) >= sizeof line)
                    throw "invalid edge row";
                output.append(line, size_t(n));
                ++rows;
            }
        }
    }

    void outline(ID2D1Factory *factory) {
        ComPtr<ID2D1PathGeometry> path;
        ComPtr<ID2D1GeometrySink> sink;
        check(factory->CreatePathGeometry(&path));
        check(path->Open(&sink));
        check(run.fontFace->GetGlyphRunOutline(run.fontEmSize, run.glyphIndices, run.glyphAdvances,
            run.glyphOffsets, run.glyphCount, FALSE, FALSE, sink.Get()));
        check(sink->Close());
        params(DWRITE_PIXEL_GEOMETRY_RGB, 10, 0, 0.5f, DWRITE_RENDERING_MODE_OUTLINE);
        target->SetAntialiasMode(D2D1_ANTIALIAS_MODE_PER_PRIMITIVE);
        // Move the outline only. Moving the DC also shifts a patterned brush.
        ComPtr<ID2D1TransformedGeometry> placed;
        const auto translation = D2D1::Matrix3x2F::Translation(6, 32);
        check(factory->CreateTransformedGeometry(path.Get(), &translation, &placed));
        for (auto aa : {D2D1_TEXT_ANTIALIAS_MODE_DEFAULT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE}) {
            target->SetTextAntialiasMode(aa);
            for (int inverse : {0, 1}) {
                for (int kind = 0; kind < 8; ++kind) {
                    for (float v : {0.f, 127/255.f, 254/255.f, 0x1.fffffep-1f, 1.f}) {
                        auto brush = outline_brush(kind, inverse ? 0u : 0xffffffu, v);
                        DWORD text[48 * 48];
                        for (int route : {0, 1}) {
                            target->BeginDraw();
                            target->Clear(D2D1::ColorF(inverse ? 0xffffffu : 0u));
                            if (route == 0) {
                                target->DrawGlyphRun({6, 32}, &run, brush.Get(), DWRITE_MEASURING_MODE_NATURAL);
                            } else {
                                target->FillGeometry(placed.Get(), brush.Get());
                            }
                            check(target->EndDraw());
                            if (!GdiFlush())
                                throw "cannot flush DIB";
                            if (!route)
                                std::memcpy(text, pixels, sizeof text);
                        }
                        unsigned diff = 0;
                        for (int i = 0; i < 48 * 48; ++i)
                            if ((text[i] ^ pixels[i]) & 0xffffffUL)
                                ++diff;
                        unsigned bits;
                        static_assert(sizeof(bits) == sizeof(v));
                        std::memcpy(&bits, &v, sizeof bits);
                        constexpr int pos = 20 * 48 + 15;
                        char line[64];
                        int n = std::snprintf(line, sizeof line, "%d %d %d %08x %06lx %06lx %u\n",
                            int(aa), inverse, kind, bits, text[pos] & 0xffffffUL, pixels[pos] & 0xffffffUL, diff);
                        if (n < 0 || size_t(n) >= sizeof line)
                            throw "invalid outline row";
                        output.append(line, size_t(n));
                        ++rows;
                    }
                }
            }
        }
    }

    // Record EndDraw separately. A failed draw has no pixel payload.
    void text_aa() {
        ComPtr<ID2D1SolidColorBrush> white;
        check(target->CreateSolidColorBrush(D2D1::ColorF(0xffffffu), &white));
        for (int m = 0; m <= 6; ++m) {
            for (int aa = 0; aa <= 3; ++aa) {
                target->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE(aa));
                for (int geo : {1, 2, 0}) {
                    for (int t : {0, 1, 7, 100, 125, 250, 375, 499, 500, 501, 625, 750, 875, 999, 1000}) {
                        params(DWRITE_PIXEL_GEOMETRY(geo), 10, 0, t / 1000.f, DWRITE_RENDERING_MODE(m));
                        target->BeginDraw();
                        target->Clear(D2D1::ColorF(0u));
                        target->DrawGlyphRun({6, 32}, &run, white.Get(), DWRITE_MEASURING_MODE_NATURAL);
                        HRESULT hr = target->EndDraw();
                        char prefix[48];
                        int n = std::snprintf(prefix, sizeof prefix, "%d %d %d %d %08lx", m, aa, geo, t, static_cast<unsigned long>(hr));
                        if (n < 0 || size_t(n) >= sizeof prefix)
                            throw "invalid text AA prefix";
                        output.append(prefix, size_t(n));
                        if (SUCCEEDED(hr))
                            append_pixels(14);
                        else {
                            output += '\n';
                            ++rows;
                        }
                    }
                }
            }
        }
    }

    void boundaries() {
        target->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);
        for (auto rendering : {DWRITE_RENDERING_MODE_NATURAL, DWRITE_RENDERING_MODE_NATURAL_SYMMETRIC}) {
            for (auto geo : {DWRITE_PIXEL_GEOMETRY_RGB, DWRITE_PIXEL_GEOMETRY_BGR}) {
                auto sample = [&](unsigned bits) {
                    float level;
                    static_assert(sizeof(level) == sizeof(bits));
                    std::memcpy(&level, &bits, sizeof level);
                    params(geo, 10, 0, level, rendering);
                    char prefix[32];
                    int n = std::snprintf(prefix, sizeof prefix, "%d %d %08x", int(rendering), int(geo), bits);
                    if (n != 12)
                        throw "invalid boundary prefix";
                    output.append(prefix, 12);
                    draw(D2D1::ColorF(0xffffffu), 1.f, 0);
                };
                for (unsigned bits : {0u, 0x3e000000u, 0x3e800000u, 0x3f000000u, 0x3f400000u, 0x3f600000u, 0x3f800000u})
                    sample(bits);
                for (int k = 1; k < 85; ++k) {
                    float level = k / 85.f;
                    int bits;
                    static_assert(sizeof(level) == sizeof(bits));
                    std::memcpy(&bits, &level, sizeof bits);
                    for (int offset : {-16, -2, -1, 0, 1, 2, 16})
                        sample(unsigned(bits + offset));
                }
            }
        }
    }

    // Levels: geometry, thousandths, ink. Zero: AA case, geometry, tenths of
    // gamma and contrast, ink. AA cases: ClearType 0, grayscale 0 and 1.
    void fixed_colors(Mode mode) {
        constexpr int levels[] = {0,1,7,100,125,250,375,500,625,750,875,999,1000};
        const bool sweep = mode == Mode::Levels || mode == Mode::Tiny;
        for (int aa = 0; aa < (sweep ? 1 : 3); ++aa) {
            target->SetTextAntialiasMode(aa ? D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE
                                             : D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);
            for (auto geo : {DWRITE_PIXEL_GEOMETRY_RGB, DWRITE_PIXEL_GEOMETRY_BGR}) {
                const char *name = geo == DWRITE_PIXEL_GEOMETRY_RGB ? "RGB" : "BGR";
                auto group = [&](int g, int k, int t) {
                    float level = t / 1000.f;
                    if (mode == Mode::Tiny) {
                        static_assert(sizeof(level) == sizeof(t));
                        std::memcpy(&level, &t, sizeof level);
                    }
                    params(geo, g, k, level);
                    for (int c = 0; c < (sweep ? 3 : 14); ++c) {
                        char prefix[64];
                        int n = sweep
                            ? std::snprintf(prefix, sizeof prefix, mode == Mode::Tiny ? "%s %08x %d" : "%s %u %d", name, unsigned(t), c)
                            : std::snprintf(prefix, sizeof prefix, "%d %s %d %d %d", aa, name, g, k, c);
                        if (n <= 0 || n >= int(sizeof prefix))
                            throw "invalid header";
                        output += prefix;
                        draw(inks[c], c == 1 ? .8f : c == 2 ? .5f : 1.f,
                             c < 3 ? 0x33661au : c == 4 ? 0xffffffu : 0u);
                    }
                };
                if (mode == Mode::Tiny) {
                    for (int bits : {0, 1, 2, 0x00400000, 0x007fffff, 0x00800000, 0x00800001,
                                     0x32ffffff, 0x33000000, 0x33000001, 0x33000002,
                                     0x332aaaaa, 0x332aaaab, 0x33aaaaaa, 0x33aaaaab,
                                     0x34200000, 0x34200001, 0x347fffff, 0x34800000,
                                     0x34900000, 0x34900001,
                                     0x3a800000, 0x3b000000, 0x3b800000, 0x3b808081, 0x3c000000})
                        group(18, 5, bits);
                } else if (mode == Mode::Levels) {
                    for (int t : levels)
                        group(18, 5, t);
                } else {
                    for (int g : {10, 18})
                        for (int k : {0, 5})
                            group(g, k, aa == 2 ? 1000 : 0);
                }
            }
        }
    }

    // Grid: index, gamma and contrast in tenths, three f32 ink values, background.
    void grid() {
        target->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_CLEARTYPE);
        unsigned state = 0x1256;
        auto next = [&]() {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            return state;
        };
        auto unit = [&]() { return (next() % 257) / 256.f; };
        for (int c = 0; c < 256; ++c) {
            // Advance the sequence even when substituting midpoint colors.
            D2D1_COLOR_F color{unit(), unit(), unit(), 1};
            if (c >= 128)
                color = {(c - 128 + .5f) / 255.f, (255 - c + .5f) / 255.f, .3f, 1};
            unsigned bg = next() & 0xffffffu;
            for (int g : {10, 18}) {
                for (int k : {0, 5}) {
                    params(DWRITE_PIXEL_GEOMETRY_RGB, g, k, 0);
                    char prefix[128];
                    int n = std::snprintf(prefix, sizeof prefix, "%d %d %d %.9g %.9g %.9g %06x",
                                          c, g, k, color.r, color.g, color.b, bg);
                    if (n <= 0 || n >= int(sizeof prefix))
                        throw "invalid grid header";
                    output += prefix;
                    draw(color, 1, bg);
                }
            }
        }
    }
};

std::string capture(Mode mode, const wchar_t *path) {
    BYTE bytes[784];
    read_triangle(path, bytes);
    ComPtr<IDWriteFactory5> dw;
    check(DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED, __uuidof(IDWriteFactory5),
                              reinterpret_cast<IUnknown **>(dw.GetAddressOf())));
    ComPtr<IDWriteInMemoryFontFileLoader> loader;
    check(dw->CreateInMemoryFontFileLoader(&loader));
    check(dw->RegisterFontFileLoader(loader.Get()));
    ComPtr<IDWriteFontFile> file;
    check(loader->CreateInMemoryFontFileReference(dw.Get(), bytes, sizeof bytes, nullptr, &file));
    IDWriteFontFile *files[] = {file.Get()};
    ComPtr<IDWriteFontFace> face;
    check(dw->CreateFontFace(DWRITE_FONT_FACE_TYPE_TRUETYPE, 1, files, 0, DWRITE_FONT_SIMULATIONS_NONE, &face));
    if (face->GetGlyphCount() <= 1)
        throw "missing glyph";
    UINT16 glyph = 1;
    FLOAT advance = 24;
    DWRITE_GLYPH_OFFSET offset{};
    DWRITE_GLYPH_RUN run{face.Get(), 32, 1, &glyph, &advance, &offset, FALSE, 0};
    ComPtr<ID2D1Factory> factory;
    check(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, factory.GetAddressOf()));
    Surface surface;
    ComPtr<ID2D1DCRenderTarget> target;
    auto props = D2D1::RenderTargetProperties(D2D1_RENDER_TARGET_TYPE_SOFTWARE,
        D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_IGNORE), 96, 96);
    check(factory->CreateDCRenderTarget(&props, &target));
    surface.bind(target.Get());
    Probe probe{dw.Get(), target.Get(), run, static_cast<const DWORD *>(surface.bits), {}};
    if (mode == Mode::Shear)
        probe.shear(factory.Get());
    else if (mode == Mode::Edges)
        probe.edges(factory.Get());
    else if (mode == Mode::Outline)
        probe.outline(factory.Get());
    else if (mode == Mode::TextAA)
        probe.text_aa();
    else if (mode == Mode::Boundary)
        probe.boundaries();
    else if (mode == Mode::Grid)
        probe.grid();
    else
        probe.fixed_colors(mode);
    if (probe.rows != (mode == Mode::Shear ? 2425 : mode == Mode::Edges ? 32768 : mode == Mode::Outline ? 160 : mode == Mode::TextAA ? 1260 : mode == Mode::Boundary ? 2380 : mode == Mode::Grid ? 1024 : mode == Mode::Zero ? 336 : mode == Mode::Tiny ? 156 : 78))
        throw "incomplete measurement";
    target.Reset();
    face.Reset();
    file.Reset();
    check(dw->UnregisterFontFileLoader(loader.Get()));
    return probe.output;
}
} // namespace

int wmain(int argc, wchar_t **argv) {
    try {
        if (argc != 3)
            throw "expected --shear, --edges, --levels, --outline, --text-aa, --boundary, --tiny, --zero or --grid and an absolute triangle path";
        Mode mode;
        if (!std::wcscmp(argv[1], L"--levels"))
            mode = Mode::Levels;
        else if (!std::wcscmp(argv[1], L"--zero"))
            mode = Mode::Zero;
        else if (!std::wcscmp(argv[1], L"--grid"))
            mode = Mode::Grid;
        else if (!std::wcscmp(argv[1], L"--shear"))
            mode = Mode::Shear;
        else if (!std::wcscmp(argv[1], L"--edges"))
            mode = Mode::Edges;
        else if (!std::wcscmp(argv[1], L"--outline"))
            mode = Mode::Outline;
        else if (!std::wcscmp(argv[1], L"--text-aa"))
            mode = Mode::TextAA;
        else if (!std::wcscmp(argv[1], L"--boundary"))
            mode = Mode::Boundary;
        else if (!std::wcscmp(argv[1], L"--tiny"))
            mode = Mode::Tiny;
        else
            throw "unknown measurement";
        if (_setmode(_fileno(stdout), _O_BINARY) == -1)
            throw "cannot set binary stdout";
        const auto data = capture(mode, argv[2]);
        if (std::fwrite(data.data(), 1, data.size(), stdout) != data.size() ||
            std::fflush(stdout) || std::ferror(stdout))
            throw "stdout write failed";
        return 0;
    } catch (const char *message) {
        std::fprintf(stderr, "%s\n", message);
    } catch (...) {
        std::fputs("measurement failed\n", stderr);
    }
    return 1;
}
