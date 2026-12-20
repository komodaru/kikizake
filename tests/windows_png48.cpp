// A two-pixel 16-bit-per-channel RGB PNG, no profile, gamma, or alpha.
// WIC must preserve the samples; GDI+ must preserve red/blue orientation in
// both direct pixel access and a 1:1 draw. Record the source format separately.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <objidl.h>
#include <gdiplus.h>
#include <shlwapi.h>
#include <wincodec.h>
#include <wrl/client.h>
#include <cstdio>

using Microsoft::WRL::ComPtr;
using namespace Gdiplus;

static constexpr BYTE png[] = {
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d,
    0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x01,
    0x10, 0x02, 0x00, 0x00, 0x00, 0x2b, 0xd0, 0x34, 0x9e, 0x00, 0x00, 0x00,
    0x18, 0x49, 0x44, 0x41, 0x54, 0x78, 0x01, 0x01, 0x0d, 0x00, 0xf2, 0xff,
    0x00, 0xff, 0xff, 0x40, 0x41, 0x00, 0x00, 0x00, 0x00, 0x80, 0x81, 0xff,
    0xff, 0x22, 0x3f, 0x05, 0x7f, 0xb4, 0xfd, 0x06, 0x47, 0x00, 0x00, 0x00,
    0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
};

static bool check(bool pass, const char* name) {
    if (!pass) std::fprintf(stderr, "png48 failed: %s\n", name);
    return pass;
}

static bool wic() {
    ComPtr<IWICImagingFactory> factory;
    if (!check(SUCCEEDED(CoCreateInstance(CLSID_WICImagingFactory, nullptr,
          CLSCTX_INPROC_SERVER, IID_PPV_ARGS(factory.GetAddressOf()))), "WIC factory")) return false;
    ComPtr<IStream> stream;
    stream.Attach(SHCreateMemStream(png, static_cast<UINT>(sizeof png)));
    if (!check(stream.Get() != nullptr, "WIC stream")) return false;
    ComPtr<IWICBitmapDecoder> decoder;
    if (!check(SUCCEEDED(factory->CreateDecoderFromStream(stream.Get(), nullptr,
          WICDecodeMetadataCacheOnLoad, decoder.GetAddressOf())), "WIC decode")) return false;
    ComPtr<IWICBitmapFrameDecode> frame;
    if (!check(SUCCEEDED(decoder->GetFrame(0, frame.GetAddressOf())), "WIC frame")) return false;
    GUID format{};
    UINT width = 0, height = 0;
    if (!check(SUCCEEDED(frame->GetPixelFormat(&format)) &&
          SUCCEEDED(frame->GetSize(&width, &height)) && width == 2 && height == 1,
          "WIC format and dimensions")) return false;
    const bool rgb = IsEqualGUID(format, GUID_WICPixelFormat48bppRGB);
    const bool bgr = IsEqualGUID(format, GUID_WICPixelFormat48bppBGR);
    std::printf("wic.format rgb48=%d bgr48=%d\n", rgb, bgr);
    if (!check(rgb, "WIC native PNG format must be RGB48")) return false;
    // PNG samples are big-endian in the file. WIC outputs native 16-bit words.
    BYTE pixels[12]{};
    if (!check(SUCCEEDED(frame->CopyPixels(nullptr, 12, 12, pixels)), "WIC sample copy"))
        return false;
    auto sample = [&pixels](unsigned i) -> unsigned {
        return pixels[i * 2] | (static_cast<unsigned>(pixels[i * 2 + 1]) << 8);
    };
    std::printf("wic.rgb16 %04x %04x %04x | %04x %04x %04x\n",
        sample(0), sample(1), sample(2), sample(3), sample(4), sample(5));
    return check(sample(0) == 0xffff && sample(1) == 0x4041 && sample(2) == 0 &&
                 sample(3) == 0 && sample(4) == 0x8081 && sample(5) == 0xffff,
                 "WIC 16-bit sample order and precision");
}

static bool colors(Bitmap& bitmap, const char* label) {
    Color first, second;
    if (!check(bitmap.GetPixel(0, 0, &first) == Ok && bitmap.GetPixel(1, 0, &second) == Ok,
               label)) return false;
    std::printf("%s %08lx | %08lx\n", label, static_cast<unsigned long>(first.GetValue()),
                static_cast<unsigned long>(second.GetValue()));
    // The 16->8 rounding rule is not under test. Endpoints separately catch a
    // channel swap; the two distinct mid-green samples catch row/pixel mixups.
    return check(first.GetA() == 255 && first.GetR() >= 250 && first.GetB() <= 5 &&
                 first.GetG() >= 62 && first.GetG() <= 66 &&
                 second.GetA() == 255 && second.GetR() <= 5 && second.GetB() >= 250 &&
                 second.GetG() >= 126 && second.GetG() <= 130, label);
}

static bool gdiplus() {
    ComPtr<IStream> stream;
    stream.Attach(SHCreateMemStream(png, static_cast<UINT>(sizeof png)));
    if (!check(stream.Get() != nullptr, "GDI+ stream")) return false;
    Bitmap image(stream.Get(), FALSE);
    if (!check(image.GetLastStatus() == Ok, "GDI+ decode")) return false;
    const PixelFormat format = image.GetPixelFormat();
    std::printf("gdip.format %08lx\n", static_cast<unsigned long>(format));
    if (!check(format != PixelFormatUndefined && image.GetWidth() == 2 && image.GetHeight() == 1,
               "GDI+ format and dimensions")) return false;
    const bool direct = colors(image, "gdip.getpixel.argb");
    Bitmap target(2, 1, PixelFormat32bppARGB);
    if (!check(target.GetLastStatus() == Ok, "GDI+ render target")) return false;
    {
        Graphics renderer(&target);
        if (!check(renderer.GetLastStatus() == Ok &&
                   renderer.SetCompositingMode(CompositingModeSourceCopy) == Ok &&
                   renderer.SetInterpolationMode(InterpolationModeNearestNeighbor) == Ok &&
                   renderer.Clear(Color(0, 0, 0, 0)) == Ok &&
                   renderer.DrawImage(&image, Rect(0, 0, 2, 1), 0, 0, 2, 1, UnitPixel) == Ok,
                   "GDI+ 1:1 draw")) return false;
    }
    const bool rendered = colors(target, "gdip.draw.argb");
    return direct && rendered;
}

int main() {
    if (!check(SUCCEEDED(CoInitializeEx(nullptr, COINIT_MULTITHREADED)), "COM initialization"))
        return 1;
    ULONG_PTR token = 0;
    GdiplusStartupInput settings;
    if (!check(GdiplusStartup(&token, &settings, nullptr) == Ok, "GDI+ startup")) {
        CoUninitialize();
        return 1;
    }
    const bool wic_ok = wic();
    const bool gdip_ok = gdiplus();
    GdiplusShutdown(token);
    CoUninitialize();
    return wic_ok && gdip_ok ? 0 : 1;
}
