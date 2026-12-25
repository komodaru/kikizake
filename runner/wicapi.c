#include "core.h"
#include <wincodec.h>
#include <wincodecsdk.h>
#include <propidl.h>
#include <objidl.h>
#include "wicapi_modern.h"

/* SDK calls the same C vtable slot DoesSupportChromakey; MinGW uses ChromaKey. */
#ifndef IWICBitmapDecoderInfo_DoesSupportChromaKey
#define IWICBitmapDecoderInfo_DoesSupportChromaKey IWICBitmapDecoderInfo_DoesSupportChromakey
#endif

HRESULT WINAPI WICMatchMetadataContent(REFGUID guidContainerFormat, const GUID *pguidVendor, IStream *pIStream, GUID *pguidMetadataFormat);
HRESULT WINAPI WICSerializeMetadataContent(REFGUID guidContainerFormat, IWICMetadataWriter *pIWriter, DWORD dwPersistOptions, IStream *pIStream);
HRESULT WINAPI WICGetMetadataContentSize(REFGUID guidContainerFormat, IWICMetadataWriter *pIWriter, ULARGE_INTEGER *pcbSize);

/* WIC API-surface smoke operations. Each operation acquires real WIC objects, invokes a
 * method group in a fixed order and prints one packed line of HRESULTs. The lines are
 * intentionally normalized: no versions, file names, registry strings, or codec counts. */

static IWICImagingFactory *fac;

static const GUID KZIID_IWICComponentFactory = { 0x412d0c3a, 0x9650, 0x44fa, { 0xaf, 0x5b, 0xdd, 0x2a, 0x06, 0xc8, 0xe8, 0xfb } };
static const GUID KZIID_IWICMetadataBlockReader = { 0xfeaa2a8d, 0xb3f3, 0x43e4, { 0xb2, 0x5c, 0xd1, 0xde, 0x99, 0x0a, 0x1a, 0xe1 } };
static const GUID KZIID_IWICMetadataBlockWriter = { 0x08fb9676, 0xb444, 0x41e8, { 0x8d, 0xbe, 0x6a, 0x53, 0xa5, 0x42, 0xbf, 0xf1 } };
static const GUID KZIID_IWICMetadataReaderInfo = { 0xeebf1f5b, 0x07c1, 0x4447, { 0xa3, 0xab, 0x22, 0xac, 0xaf, 0x78, 0xa8, 0x04 } };
static const GUID KZIID_IWICMetadataWriterInfo = { 0xb22e3fba, 0x3925, 0x4323, { 0xb5, 0xc1, 0x9e, 0xbf, 0xc4, 0x30, 0xf2, 0x36 } };
static const GUID KZIID_IWICStreamProvider = { 0x449494bc, 0xb468, 0x4927, { 0x96, 0xd7, 0xba, 0x90, 0xd3, 0x1a, 0xb5, 0x05 } };
static const GUID KZIID_IWICPersistStream = { 0x00675040, 0x6908, 0x45f8, { 0x86, 0xa3, 0x49, 0xc7, 0xdf, 0xd6, 0xd9, 0xad } };
static const GUID META_TEXT = { 0x568d8936, 0xc0a9, 0x4923, { 0x90, 0x5d, 0xdf, 0x2b, 0x38, 0x23, 0x8f, 0xbc } };
static const GUID CLSID_UNKNOWN_METADATA_READER = { 0x699745c2, 0x5066, 0x4b82, { 0xa8, 0xe3, 0xd4, 0x04, 0x78, 0xdb, 0xec, 0x8c } };
static const GUID CLSID_UNKNOWN_METADATA_WRITER = { 0xa09cca86, 0x27ba, 0x4f39, { 0x90, 0x53, 0x12, 0x1f, 0xa4, 0xdc, 0x08, 0xfc } };

#define MAXHR 160
static HRESULT hrs[MAXHR];
static int nhr;
static void hr1(HRESULT hr) {
    if (nhr < MAXHR) hrs[nhr++] = hr;
}
static void hrline(const char *name) {
    out("%s", name);
    for (int i = 0; i < nhr; i++) out(" %08lx", (unsigned long)hrs[i]);
    out("\n");
    nhr = 0;
}
static void rel(IUnknown *p) {
    if (p) IUnknown_Release(p);
}
static void *q(IUnknown *p, REFIID iid) {
    void *answer = NULL;
    if (p && SUCCEEDED(IUnknown_QueryInterface(p, iid, &answer))) return answer;
    return NULL;
}

static int init(void) {
    if (!fac) {
        CoInitializeEx(NULL, COINIT_MULTITHREADED);
        HRESULT hr = CoCreateInstance(&CLSID_WICImagingFactory, NULL, CLSCTX_INPROC_SERVER, &IID_IWICImagingFactory, (void **)&fac);
        if (FAILED(hr)) fac = NULL;
    }
    if (!fac) out("%s missing\n", tok[0]);
    return fac != NULL;
}

static IStream *memstream(void) {
    IStream *s = NULL;
    if (FAILED(CreateStreamOnHGlobal(NULL, TRUE, &s))) return NULL;
    return s;
}

static IWICBitmap *make_bitmap(UINT w, UINT h) {
    IWICBitmap *b = NULL;
    if (FAILED(IWICImagingFactory_CreateBitmap(fac, w, h, &GUID_WICPixelFormat32bppBGRA, WICBitmapCacheOnLoad, &b))) return NULL;
    return b;
}

/* finish a 2x2 BGRA encode frame created by encode_frame; returns the frame commit result. */
static HRESULT finish_frame(IWICBitmapFrameEncode *frame) {
    HRESULT hr = IWICBitmapFrameEncode_Initialize(frame, NULL);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetSize(frame, 2, 2);
    GUID format = GUID_WICPixelFormat32bppBGRA;
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetPixelFormat(frame, &format);
    if (SUCCEEDED(hr)) {
        IWICBitmap *b = make_bitmap(2, 2);
        hr = IWICBitmapFrameEncode_WriteSource(frame, (IWICBitmapSource *)b, NULL);
        rel((IUnknown *)b);
    }
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_Commit(frame);
    return hr;
}

/* create an encoder and an uncommitted frame in memory; all outputs are NULL on failure */
static void encode_frame(REFGUID container, IStream **stream_out, IWICBitmapEncoder **encoder_out, IWICBitmapFrameEncode **frame_out) {
    *stream_out = NULL;
    *encoder_out = NULL;
    *frame_out = NULL;
    IStream *stream = memstream();
    if (!stream) return;
    IWICBitmapEncoder *encoder = NULL;
    if (FAILED(IWICImagingFactory_CreateEncoder(fac, container, NULL, &encoder))) goto bad;
    if (FAILED(IWICBitmapEncoder_Initialize(encoder, stream, WICBitmapEncoderNoCache))) goto bad;
    IWICBitmapFrameEncode *frame = NULL;
    IPropertyBag2 *bag = NULL;
    if (FAILED(IWICBitmapEncoder_CreateNewFrame(encoder, &frame, &bag))) goto bad;
    rel((IUnknown *)bag);
    *stream_out = stream;
    *encoder_out = encoder;
    *frame_out = frame;
    return;
bad:
    rel((IUnknown *)encoder);
    rel((IUnknown *)stream);
}

/* encode one 2x2 image, rewind the stream and decode it again */
static void encoded_decoder(REFGUID container, IStream **stream_out, IWICBitmapDecoder **decoder_out) {
    *stream_out = NULL;
    *decoder_out = NULL;
    IStream *stream = NULL;
    IWICBitmapEncoder *encoder = NULL;
    IWICBitmapFrameEncode *frame = NULL;
    encode_frame(container, &stream, &encoder, &frame);
    if (!stream) return;
    HRESULT hr = finish_frame(frame);
    if (SUCCEEDED(hr)) hr = IWICBitmapEncoder_Commit(encoder);
    rel((IUnknown *)frame);
    rel((IUnknown *)encoder);
    if (FAILED(hr)) goto bad;
    LARGE_INTEGER zero;
    zero.QuadPart = 0;
    if (FAILED(IStream_Seek(stream, zero, STREAM_SEEK_SET, NULL))) goto bad;
    IWICBitmapDecoder *decoder = NULL;
    if (FAILED(IWICImagingFactory_CreateDecoderFromStream(fac, stream, NULL, WICDecodeMetadataCacheOnLoad, &decoder))) goto bad;
    *stream_out = stream;
    *decoder_out = decoder;
    return;
bad:
    rel((IUnknown *)stream);
}

/* component information for one registered component, without depending on enumeration order */
static void *known_component(REFCLSID clsid, REFIID iid) {
    IWICComponentInfo *base = NULL;
    if (FAILED(IWICImagingFactory_CreateComponentInfo(fac, clsid, &base))) return NULL;
    void *answer = q((IUnknown *)base, iid);
    rel((IUnknown *)base);
    return answer;
}

/* wapifactory: every IWICImagingFactory creation method in declaration order. */
static void op_factory(void) {
    if (!init()) return;
    IWICBitmapDecoder *decoder = NULL;
    IWICBitmapFrameDecode *frame = NULL;
    IStream *pngstream = NULL;
    encoded_decoder(&GUID_ContainerFormatPng, &pngstream, &decoder);
    if (decoder) IWICBitmapDecoder_GetFrame(decoder, 0, &frame);
    IWICBitmap *bitmap = make_bitmap(2, 2);

    WCHAR badpath[] = L"kikizake-no-such-file.png";
    IWICBitmapDecoder *outd = NULL;
    hr1(IWICImagingFactory_CreateDecoderFromFilename(fac, badpath, NULL, GENERIC_READ, WICDecodeMetadataCacheOnLoad, &outd));
    rel((IUnknown *)outd);
    outd = NULL;
    hr1(IWICImagingFactory_CreateDecoderFromStream(fac, pngstream, NULL, WICDecodeMetadataCacheOnLoad, &outd));
    rel((IUnknown *)outd);
    outd = NULL;
    hr1(IWICImagingFactory_CreateDecoderFromFileHandle(fac, 0, NULL, WICDecodeMetadataCacheOnLoad, &outd));
    rel((IUnknown *)outd);

    IWICComponentInfo *info = NULL;
    hr1(IWICImagingFactory_CreateComponentInfo(fac, &CLSID_WICPngDecoder, &info));
    rel((IUnknown *)info);
    outd = NULL;
    hr1(IWICImagingFactory_CreateDecoder(fac, &GUID_ContainerFormatPng, NULL, &outd));
    rel((IUnknown *)outd);
    IWICBitmapEncoder *enc = NULL;
    hr1(IWICImagingFactory_CreateEncoder(fac, &GUID_ContainerFormatPng, NULL, &enc));
    rel((IUnknown *)enc);
    IWICPalette *pal = NULL;
    hr1(IWICImagingFactory_CreatePalette(fac, &pal));
    rel((IUnknown *)pal);
    IWICFormatConverter *conv = NULL;
    hr1(IWICImagingFactory_CreateFormatConverter(fac, &conv));
    rel((IUnknown *)conv);
    IWICBitmapScaler *scaler = NULL;
    hr1(IWICImagingFactory_CreateBitmapScaler(fac, &scaler));
    rel((IUnknown *)scaler);
    IWICBitmapClipper *clipper = NULL;
    hr1(IWICImagingFactory_CreateBitmapClipper(fac, &clipper));
    rel((IUnknown *)clipper);
    IWICBitmapFlipRotator *flip = NULL;
    hr1(IWICImagingFactory_CreateBitmapFlipRotator(fac, &flip));
    rel((IUnknown *)flip);
    IWICStream *stream = NULL;
    hr1(IWICImagingFactory_CreateStream(fac, &stream));
    rel((IUnknown *)stream);
    IWICColorContext *ctx = NULL;
    hr1(IWICImagingFactory_CreateColorContext(fac, &ctx));
    rel((IUnknown *)ctx);
    IWICColorTransform *ct = NULL;
    hr1(IWICImagingFactory_CreateColorTransformer(fac, &ct));
    rel((IUnknown *)ct);
    IWICBitmap *bmp = NULL;
    hr1(IWICImagingFactory_CreateBitmap(fac, 2, 2, &GUID_WICPixelFormat32bppBGRA, WICBitmapCacheOnLoad, &bmp));
    rel((IUnknown *)bmp);
    bmp = NULL;
    IWICBitmap *srcbmp = NULL;
    hr1(IWICImagingFactory_CreateBitmapFromSource(fac, (IWICBitmapSource *)bitmap, WICBitmapCacheOnLoad, &srcbmp));
    rel((IUnknown *)srcbmp);
    srcbmp = NULL;
    hr1(IWICImagingFactory_CreateBitmapFromSourceRect(fac, (IWICBitmapSource *)bitmap, 0, 0, 1, 1, &srcbmp));
    rel((IUnknown *)srcbmp);
    unsigned char px[16] = { 0 };
    bmp = NULL;
    hr1(IWICImagingFactory_CreateBitmapFromMemory(fac, 2, 2, &GUID_WICPixelFormat32bppBGRA, 8, sizeof px, px, &bmp));
    rel((IUnknown *)bmp);
    bmp = NULL;
    hr1(IWICImagingFactory_CreateBitmapFromHBITMAP(fac, NULL, NULL, WICBitmapUseAlpha, &bmp));
    rel((IUnknown *)bmp);
    bmp = NULL;
    hr1(IWICImagingFactory_CreateBitmapFromHICON(fac, NULL, &bmp));
    rel((IUnknown *)bmp);
    IEnumUnknown *en = NULL;
    hr1(IWICImagingFactory_CreateComponentEnumerator(fac, WICDecoder, 0, &en));
    rel((IUnknown *)en);
    IWICFastMetadataEncoder *fast = NULL;
    hr1(IWICImagingFactory_CreateFastMetadataEncoderFromDecoder(fac, decoder, &fast));
    rel((IUnknown *)fast);
    fast = NULL;
    hr1(IWICImagingFactory_CreateFastMetadataEncoderFromFrameDecode(fac, frame, &fast));
    rel((IUnknown *)fast);
    IWICMetadataQueryWriter *qw = NULL;
    hr1(IWICImagingFactory_CreateQueryWriter(fac, &META_TEXT, NULL, &qw));
    rel((IUnknown *)qw);
    IWICMetadataQueryReader *qr = NULL;
    if (frame) IWICBitmapFrameDecode_GetMetadataQueryReader(frame, &qr);
    qw = NULL;
    hr1(IWICImagingFactory_CreateQueryWriterFromReader(fac, qr, NULL, &qw));
    rel((IUnknown *)qw);
    rel((IUnknown *)qr);
    hrline("wapifactory");
    rel((IUnknown *)frame);
    rel((IUnknown *)decoder);
    rel((IUnknown *)pngstream);
    rel((IUnknown *)bitmap);
    rel((IUnknown *)bmp);
}

/* wapiexports: WIC exported helper functions. */
static void op_exports(void) {
    if (!init()) return;
    IWICBitmap *bitmap = make_bitmap(2, 2);
    IWICBitmapSource *converted = NULL;
    hr1(WICConvertBitmapSource(&GUID_WICPixelFormat32bppBGR, (IWICBitmapSource *)bitmap, &converted));
    rel((IUnknown *)converted);
    IWICBitmap *section = NULL;
    hr1(WICCreateBitmapFromSection(2, 2, &GUID_WICPixelFormat32bppBGRA, NULL, 8, 0, &section));
    rel((IUnknown *)section);
    section = NULL;
    hr1(WICCreateBitmapFromSectionEx(2, 2, &GUID_WICPixelFormat32bppBGRA, NULL, 8, 0, WICSectionAccessLevelReadWrite, &section));
    rel((IUnknown *)section);
    WCHAR text[64];
    UINT actual = 0;
    hr1(WICMapGuidToShortName(&GUID_WICPixelFormat32bppBGRA, 64, text, &actual));
    GUID format = GUID_WICPixelFormat32bppBGRA;
    hr1(WICMapShortNameToGuid(L"32bppBGRA", &format));
    WCHAR schema[64];
    actual = 0;
    hr1(WICMapSchemaToName(&META_TEXT, NULL, 64, schema, &actual));
    hrline("wapiexports");
    rel((IUnknown *)bitmap);
}

/* wapibitmap: bitmap, lock and base source methods. */
static void op_bitmap(void) {
    if (!init()) return;
    IWICBitmap *bitmap = make_bitmap(2, 2);
    IWICPalette *pal = NULL;
    IWICImagingFactory_CreatePalette(fac, &pal);
    WICColor colors[2] = { 0xff000000, 0xffffffff };
    IWICPalette_InitializeCustom(pal, colors, 2);
    hr1(IWICBitmap_SetPalette(bitmap, pal));
    hr1(IWICBitmap_SetResolution(bitmap, 96.0, 96.0));
    IWICBitmapLock *lock = NULL;
    WICRect rc = { 0, 0, 2, 2 };
    hr1(IWICBitmap_Lock(bitmap, &rc, WICBitmapLockRead | WICBitmapLockWrite, &lock));
    if (lock) {
        UINT w = 0, h = 0, stride = 0, size = 0;
        BYTE *data = NULL;
        GUID format;
        hr1(IWICBitmapLock_GetSize(lock, &w, &h));
        hr1(IWICBitmapLock_GetStride(lock, &stride));
        hr1(IWICBitmapLock_GetDataPointer(lock, &size, &data));
        hr1(IWICBitmapLock_GetPixelFormat(lock, &format));
        rel((IUnknown *)lock);
    }
    UINT w = 0, h = 0;
    GUID format;
    double x = 0, y = 0;
    hr1(IWICBitmapSource_GetSize((IWICBitmapSource *)bitmap, &w, &h));
    hr1(IWICBitmapSource_GetPixelFormat((IWICBitmapSource *)bitmap, &format));
    hr1(IWICBitmapSource_GetResolution((IWICBitmapSource *)bitmap, &x, &y));
    hr1(IWICBitmapSource_CopyPalette((IWICBitmapSource *)bitmap, pal));
    unsigned char pixels[16] = { 0 };
    hr1(IWICBitmapSource_CopyPixels((IWICBitmapSource *)bitmap, NULL, 8, sizeof pixels, pixels));
    hrline("wapibitmap");
    rel((IUnknown *)pal);
    rel((IUnknown *)bitmap);
}

/* wapipalette: every palette method. */
static void op_palette(void) {
    if (!init()) return;
    IWICPalette *pal = NULL;
    hr1(IWICImagingFactory_CreatePalette(fac, &pal));
    hr1(IWICPalette_InitializePredefined(pal, WICBitmapPaletteTypeFixedBW, FALSE));
    WICColor colors[4] = { 0xff000000, 0xffff0000, 0xff00ff00, 0xffffffff };
    hr1(IWICPalette_InitializeCustom(pal, colors, 4));
    IWICBitmap *bitmap = make_bitmap(2, 2);
    hr1(IWICPalette_InitializeFromBitmap(pal, (IWICBitmapSource *)bitmap, 4, FALSE));
    IWICPalette *copy = NULL;
    IWICImagingFactory_CreatePalette(fac, &copy);
    hr1(IWICPalette_InitializeFromPalette(copy, pal));
    WICBitmapPaletteType type = 0;
    UINT count = 0;
    BOOL bw = 0, gray = 0, alpha = 0;
    WICColor outcolors[8] = { 0 };
    UINT actual = 0;
    hr1(IWICPalette_GetType(copy, &type));
    hr1(IWICPalette_GetColorCount(copy, &count));
    hr1(IWICPalette_GetColors(copy, 8, outcolors, &actual));
    hr1(IWICPalette_IsBlackWhite(copy, &bw));
    hr1(IWICPalette_IsGrayscale(copy, &gray));
    hr1(IWICPalette_HasAlpha(copy, &alpha));
    hrline("wapipalette");
    rel((IUnknown *)copy);
    rel((IUnknown *)bitmap);
    rel((IUnknown *)pal);
}

/* wapistream: the four stream initialization methods on fresh streams. */
static void op_stream(void) {
    if (!init()) return;
    unsigned char bytes[4] = { 1, 2, 3, 4 };
    IWICStream *w = NULL;
    IWICImagingFactory_CreateStream(fac, &w);
    hr1(IWICStream_InitializeFromMemory(w, bytes, sizeof bytes));
    rel((IUnknown *)w);
    w = NULL;
    IWICImagingFactory_CreateStream(fac, &w);
    IStream *base = memstream();
    hr1(IWICStream_InitializeFromIStream(w, base));
    rel((IUnknown *)w);
    w = NULL;
    IWICImagingFactory_CreateStream(fac, &w);
    hr1(IWICStream_InitializeFromFilename(w, L"kikizake-no-such-file.bin", GENERIC_READ));
    rel((IUnknown *)w);
    w = NULL;
    IWICImagingFactory_CreateStream(fac, &w);
    ULARGE_INTEGER offset, length;
    offset.QuadPart = 0;
    length.QuadPart = 2;
    hr1(IWICStream_InitializeFromIStreamRegion(w, base, offset, length));
    rel((IUnknown *)w);
    rel((IUnknown *)base);
    hrline("wapistream");
}

/* wapicolor: color context methods and color-transform initialization. */
static void op_color(void) {
    if (!init()) return;
    IWICColorContext *a = NULL, *b = NULL;
    hr1(IWICImagingFactory_CreateColorContext(fac, &a));
    hr1(IWICColorContext_InitializeFromExifColorSpace(a, 1));
    BYTE profile[4] = { 0 };
    UINT actual = 0;
    hr1(IWICColorContext_InitializeFromMemory(a, profile, sizeof profile));
    hr1(IWICColorContext_InitializeFromFilename(a, L"kikizake-no-such-profile.icc"));
    hr1(IWICColorContext_InitializeFromExifColorSpace(a, 1));
    WICColorContextType type = 0;
    UINT exif = 0;
    hr1(IWICColorContext_GetType(a, &type));
    hr1(IWICColorContext_GetExifColorSpace(a, &exif));
    hr1(IWICColorContext_GetProfileBytes(a, sizeof profile, profile, &actual));
    IWICImagingFactory_CreateColorContext(fac, &b);
    IWICColorContext_InitializeFromExifColorSpace(b, 1);
    IWICColorTransform *ct = NULL;
    hr1(IWICImagingFactory_CreateColorTransformer(fac, &ct));
    IWICBitmap *bitmap = make_bitmap(2, 2);
    hr1(IWICColorTransform_Initialize(ct, (IWICBitmapSource *)bitmap, a, b, &GUID_WICPixelFormat32bppBGRA));
    hrline("wapicolor");
    rel((IUnknown *)ct);
    rel((IUnknown *)bitmap);
    rel((IUnknown *)b);
    rel((IUnknown *)a);
}

/* wapicomponent: component and codec information methods. */
static void op_component(void) {
    if (!init()) return;
    IWICComponentInfo *info = known_component(&CLSID_WICBmpDecoder, &IID_IWICComponentInfo);
    if (!info) { out("wapicomponent missing\n"); return; }
    WICComponentType type = 0;
    GUID clsid, vendor;
    DWORD signing = 0;
    WCHAR text[256];
    UINT actual = 0;
    hr1(IWICComponentInfo_GetComponentType(info, &type));
    hr1(IWICComponentInfo_GetCLSID(info, &clsid));
    hr1(IWICComponentInfo_GetSigningStatus(info, &signing));
    hr1(IWICComponentInfo_GetAuthor(info, 256, text, &actual));
    hr1(IWICComponentInfo_GetVendorGUID(info, &vendor));
    hr1(IWICComponentInfo_GetVersion(info, 256, text, &actual));
    hr1(IWICComponentInfo_GetSpecVersion(info, 256, text, &actual));
    hr1(IWICComponentInfo_GetFriendlyName(info, 256, text, &actual));
    rel((IUnknown *)info);

    IWICBitmapDecoderInfo *di = known_component(&CLSID_WICBmpDecoder, &IID_IWICBitmapDecoderInfo);
    GUID container;
    GUID formats[16];
    UINT count = 0;
    BOOL flag = 0;
    hr1(IWICBitmapDecoderInfo_GetContainerFormat(di, &container));
    hr1(IWICBitmapDecoderInfo_GetPixelFormats(di, 16, formats, &count));
    hr1(IWICBitmapDecoderInfo_GetColorManagementVersion(di, 256, text, &actual));
    hr1(IWICBitmapDecoderInfo_GetDeviceManufacturer(di, 256, text, &actual));
    hr1(IWICBitmapDecoderInfo_GetDeviceModels(di, 256, text, &actual));
    hr1(IWICBitmapDecoderInfo_GetMimeTypes(di, 256, text, &actual));
    hr1(IWICBitmapDecoderInfo_GetFileExtensions(di, 256, text, &actual));
    hr1(IWICBitmapDecoderInfo_DoesSupportAnimation(di, &flag));
    hr1(IWICBitmapDecoderInfo_DoesSupportChromaKey(di, &flag));
    hr1(IWICBitmapDecoderInfo_DoesSupportLossless(di, &flag));
    hr1(IWICBitmapDecoderInfo_DoesSupportMultiframe(di, &flag));
    hr1(IWICBitmapDecoderInfo_MatchesMimeType(di, L"image/bmp", &flag));
    UINT patterns = 0, bytes = 0;
    hr1(IWICBitmapDecoderInfo_GetPatterns(di, 0, NULL, &patterns, &bytes));
    IStream *empty = memstream();
    hr1(IWICBitmapDecoderInfo_MatchesPattern(di, empty, &flag));
    rel((IUnknown *)empty);
    IWICBitmapDecoder *instance = NULL;
    hr1(IWICBitmapDecoderInfo_CreateInstance(di, &instance));
    rel((IUnknown *)instance);
    rel((IUnknown *)di);

    IWICBitmapEncoderInfo *ei = known_component(&CLSID_WICBmpEncoder, &IID_IWICBitmapEncoderInfo);
    IWICBitmapEncoder *einstance = NULL;
    hr1(IWICBitmapEncoderInfo_CreateInstance(ei, &einstance));
    rel((IUnknown *)einstance);
    rel((IUnknown *)ei);
    hrline("wapicomponent");
}

/* wapiformatinfo: converter and pixel-format information methods. */
static void op_formatinfo(void) {
    if (!init()) return;
    IWICFormatConverterInfo *ci = known_component(&CLSID_WICDefaultFormatConverter, &IID_IWICFormatConverterInfo);
    if (!ci) { out("wapiformatinfo missing\n"); return; }
    GUID formats[32];
    UINT actual = 0;
    hr1(IWICFormatConverterInfo_GetPixelFormats(ci, 32, formats, &actual));
    IWICFormatConverter *converter = NULL;
    hr1(IWICFormatConverterInfo_CreateInstance(ci, &converter));
    rel((IUnknown *)converter);
    rel((IUnknown *)ci);

    IWICPixelFormatInfo *pi = known_component(&GUID_WICPixelFormat1bppIndexed, &IID_IWICPixelFormatInfo);
    GUID format;
    IWICColorContext *ctx = NULL;
    UINT bits = 0, channels = 0, maskactual = 0;
    BYTE mask[32];
    hr1(IWICPixelFormatInfo_GetFormatGUID(pi, &format));
    hr1(IWICPixelFormatInfo_GetColorContext(pi, &ctx));
    rel((IUnknown *)ctx);
    hr1(IWICPixelFormatInfo_GetBitsPerPixel(pi, &bits));
    hr1(IWICPixelFormatInfo_GetChannelCount(pi, &channels));
    hr1(IWICPixelFormatInfo_GetChannelMask(pi, 0, sizeof mask, mask, &maskactual));
    rel((IUnknown *)pi);

    IWICPixelFormatInfo2 *pi2 = known_component(&GUID_WICPixelFormat1bppIndexed, &IID_IWICPixelFormatInfo2);
    BOOL transparent = 0;
    WICPixelFormatNumericRepresentation numeric = 0;
    hr1(IWICPixelFormatInfo2_SupportsTransparency(pi2, &transparent));
    hr1(IWICPixelFormatInfo2_GetNumericRepresentation(pi2, &numeric));
    rel((IUnknown *)pi2);
    hrline("wapiformatinfo");
}

/* an initialized but uncommitted 2x2 PNG frame, suitable for metadata block access */
static void png_metadata_frame(IStream **stream_out, IWICBitmapEncoder **encoder_out, IWICBitmapFrameEncode **frame_out) {
    encode_frame(&GUID_ContainerFormatPng, stream_out, encoder_out, frame_out);
    if (!*frame_out) return;
    HRESULT hr = IWICBitmapFrameEncode_Initialize(*frame_out, NULL);
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetSize(*frame_out, 2, 2);
    GUID format = GUID_WICPixelFormat32bppBGR;
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_SetPixelFormat(*frame_out, &format);
    unsigned char pixels[24] = { 0 };
    if (SUCCEEDED(hr)) hr = IWICBitmapFrameEncode_WritePixels(*frame_out, 2, 8, sizeof pixels, pixels);
    if (FAILED(hr)) {
        rel((IUnknown *)*frame_out);
        rel((IUnknown *)*encoder_out);
        rel((IUnknown *)*stream_out);
        *frame_out = NULL;
        *encoder_out = NULL;
        *stream_out = NULL;
    }
}

static PROPVARIANT lpwstr_prop(WCHAR *text) {
    PROPVARIANT v;
    ZeroMemory(&v, sizeof v);
    v.vt = VT_LPWSTR;
    v.pwszVal = text;
    return v;
}

static IWICComponentFactory *component_factory(void) {
    return q((IUnknown *)fac, &KZIID_IWICComponentFactory);
}

static IWICMetadataWriter *text_writer(IWICComponentFactory *cf) {
    IWICMetadataWriter *writer = NULL;
    if (cf) IWICComponentFactory_CreateMetadataWriter(cf, &META_TEXT, NULL, 0, &writer);
    return writer;
}

/* wapimetainfo: metadata handler, reader-info and writer-info methods. */
static void op_metainfo(void) {
    if (!init()) return;
    IWICMetadataReaderInfo *ri = known_component(&CLSID_UNKNOWN_METADATA_READER, &KZIID_IWICMetadataReaderInfo);
    IWICMetadataWriterInfo *wi = known_component(&CLSID_UNKNOWN_METADATA_WRITER, &KZIID_IWICMetadataWriterInfo);
    if (!ri || !wi) { out("wapimetainfo missing\n"); goto done; }
    GUID format, containers[8];
    UINT count = 0, actual = 0;
    WCHAR text[256];
    BOOL flag = 0;
    hr1(IWICMetadataReaderInfo_GetMetadataFormat(ri, &format));
    hr1(IWICMetadataReaderInfo_GetContainerFormats(ri, 8, containers, &count));
    hr1(IWICMetadataReaderInfo_GetDeviceManufacturer(ri, 256, text, &actual));
    hr1(IWICMetadataReaderInfo_GetDeviceModels(ri, 256, text, &actual));
    hr1(IWICMetadataReaderInfo_DoesRequireFullStream(ri, &flag));
    hr1(IWICMetadataReaderInfo_DoesSupportPadding(ri, &flag));
    hr1(IWICMetadataReaderInfo_DoesRequireFixedSize(ri, &flag));
    UINT patterns = 0, bytes = 0;
    hr1(IWICMetadataReaderInfo_GetPatterns(ri, &GUID_ContainerFormatPng, 0, NULL, &patterns, &bytes));
    IStream *empty = memstream();
    hr1(IWICMetadataReaderInfo_MatchesPattern(ri, &GUID_ContainerFormatJpeg, empty, &flag));
    rel((IUnknown *)empty);
    IWICMetadataReader *reader = NULL;
    hr1(IWICMetadataReaderInfo_CreateInstance(ri, &reader));
    rel((IUnknown *)reader);

    WICMetadataHeader header;
    UINT header_bytes = 0;
    hr1(IWICMetadataWriterInfo_GetHeader(wi, &GUID_ContainerFormatBmp, 0, &header, &header_bytes));
    IWICMetadataWriter *writer = NULL;
    hr1(IWICMetadataWriterInfo_CreateInstance(wi, &writer));
    rel((IUnknown *)writer);
    hrline("wapimetainfo");
done:
    rel((IUnknown *)ri);
    rel((IUnknown *)wi);
}

/* wapimetadata: metadata reader/writer/value enumeration, component-factory creation and exports. */
static void op_metadata(void) {
    if (!init()) return;
    IWICComponentFactory *cf = component_factory();
    IWICMetadataWriter *writer = text_writer(cf);
    if (!cf || !writer) { out("wapimetadata missing\n"); goto done; }
    GUID format;
    IWICMetadataHandlerInfo *handler = NULL;
    UINT count = 0;
    hr1(IWICMetadataWriter_GetMetadataFormat(writer, &format));
    hr1(IWICMetadataWriter_GetMetadataHandlerInfo(writer, &handler));
    rel((IUnknown *)handler);
    hr1(IWICMetadataWriter_GetCount(writer, &count));

    PROPVARIANT schema, outv, outschema, outid, outvalue;
    ZeroMemory(&schema, sizeof schema);
    ZeroMemory(&outv, sizeof outv);
    ZeroMemory(&outschema, sizeof outschema);
    ZeroMemory(&outid, sizeof outid);
    ZeroMemory(&outvalue, sizeof outvalue);
    WCHAR key[] = L"Author";
    WCHAR body[] = L"kikizake";
    PROPVARIANT id = lpwstr_prop(key);
    PROPVARIANT value = lpwstr_prop(body);
    hr1(IWICMetadataWriter_SetValue(writer, &schema, &id, &value));
    hr1(IWICMetadataWriter_SetValueByIndex(writer, 0, &schema, &id, &value));
    hr1(IWICMetadataWriter_GetValue(writer, &schema, &id, &outv));
    hr1(IWICMetadataWriter_GetValueByIndex(writer, 0, &outschema, &outid, &outvalue));
    hr1(IWICMetadataWriter_RemoveValue(writer, &schema, &id));
    hr1(IWICMetadataWriter_RemoveValueByIndex(writer, 0));

    IWICEnumMetadataItem *en = NULL;
    hr1(IWICMetadataWriter_GetEnumerator(writer, &en));
    if (en) {
        PROPVARIANT es, ei, ev;
        ZeroMemory(&es, sizeof es);
        ZeroMemory(&ei, sizeof ei);
        ZeroMemory(&ev, sizeof ev);
        ULONG got = 0;
        hr1(IWICEnumMetadataItem_Next(en, 1, &es, &ei, &ev, &got));
        hr1(IWICEnumMetadataItem_Skip(en, 1));
        hr1(IWICEnumMetadataItem_Reset(en));
        IWICEnumMetadataItem *clone = NULL;
        hr1(IWICEnumMetadataItem_Clone(en, &clone));
        rel((IUnknown *)clone);
        rel((IUnknown *)en);
    }

    IWICMetadataReader *reader = NULL;
    hr1(IWICComponentFactory_CreateMetadataReader(cf, &META_TEXT, NULL, 0, NULL, &reader));
    rel((IUnknown *)reader);
    IWICMetadataWriter *copywriter = NULL;
    hr1(IWICComponentFactory_CreateMetadataWriterFromReader(cf, (IWICMetadataReader *)writer, NULL, &copywriter));
    rel((IUnknown *)copywriter);
    reader = NULL;
    hr1(IWICComponentFactory_CreateMetadataReaderFromContainer(cf, &GUID_ContainerFormatPng, NULL, 0, NULL, &reader));
    rel((IUnknown *)reader);
    IPropertyBag2 *bag = NULL;
    hr1(IWICComponentFactory_CreateEncoderPropertyBag(cf, NULL, 0, &bag));
    rel((IUnknown *)bag);

    IStream *stream = memstream();
    GUID matched;
    hr1(WICMatchMetadataContent(&GUID_ContainerFormatPng, NULL, stream, &matched));
    hr1(WICSerializeMetadataContent(&GUID_ContainerFormatPng, writer, 0, stream));
    ULARGE_INTEGER size;
    size.QuadPart = 0;
    hr1(WICGetMetadataContentSize(&GUID_ContainerFormatPng, writer, &size));
    rel((IUnknown *)stream);
    hrline("wapimetadata");
done:
    rel((IUnknown *)writer);
    rel((IUnknown *)cf);
}

/* wapimetablock: metadata block reader/writer methods. */
static void op_metablock(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapEncoder *encoder = NULL;
    IWICBitmapFrameEncode *frame = NULL;
    png_metadata_frame(&stream, &encoder, &frame);
    IWICMetadataBlockWriter *bw = frame ? q((IUnknown *)frame, &KZIID_IWICMetadataBlockWriter) : NULL;
    IWICComponentFactory *cf = component_factory();
    IWICMetadataWriter *writer = text_writer(cf);
    if (!bw || !writer) { out("wapimetablock missing\n"); goto done; }
    GUID container;
    UINT count = 0;
    hr1(IWICMetadataBlockWriter_GetContainerFormat(bw, &container));
    hr1(IWICMetadataBlockWriter_GetCount(bw, &count));
    hr1(IWICMetadataBlockWriter_AddWriter(bw, writer));
    hr1(IWICMetadataBlockWriter_GetCount(bw, &count));
    IWICMetadataReader *reader = NULL;
    hr1(IWICMetadataBlockWriter_GetReaderByIndex(bw, 0, &reader));
    rel((IUnknown *)reader);
    IWICMetadataWriter *indexed = NULL;
    hr1(IWICMetadataBlockWriter_GetWriterByIndex(bw, 0, &indexed));
    rel((IUnknown *)indexed);
    hr1(IWICMetadataBlockWriter_SetWriterByIndex(bw, 0, writer));
    hr1(IWICMetadataBlockWriter_RemoveWriterByIndex(bw, 0));
    hr1(IWICMetadataBlockWriter_InitializeFromBlockReader(bw, (IWICMetadataBlockReader *)bw));
    IEnumUnknown *en = NULL;
    hr1(IWICMetadataBlockWriter_GetEnumerator(bw, &en));
    if (en) {
        IUnknown *item = NULL;
        ULONG got = 0;
        IEnumUnknown_Next(en, 1, &item, &got);
        rel(item);
        rel((IUnknown *)en);
    }
    hrline("wapimetablock");
done:
    rel((IUnknown *)writer);
    rel((IUnknown *)cf);
    rel((IUnknown *)bw);
    rel((IUnknown *)frame);
    rel((IUnknown *)encoder);
    rel((IUnknown *)stream);
}

/* wapimetaquery: metadata query reader/writer methods and block-derived query objects. */
static void op_metaquery(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapEncoder *encoder = NULL;
    IWICBitmapFrameEncode *frame = NULL;
    png_metadata_frame(&stream, &encoder, &frame);
    IWICMetadataQueryWriter *qw = NULL;
    if (frame) IWICBitmapFrameEncode_GetMetadataQueryWriter(frame, &qw);
    IWICComponentFactory *cf = component_factory();
    if (!qw || !cf) { out("wapimetaquery missing\n"); goto done; }
    GUID container;
    WCHAR location[128], name[] = L"/tEXt/Author", body[] = L"kikizake";
    UINT actual = 0;
    PROPVARIANT value, text;
    ZeroMemory(&value, sizeof value);
    text = lpwstr_prop(body);
    hr1(IWICMetadataQueryWriter_GetContainerFormat(qw, &container));
    hr1(IWICMetadataQueryWriter_GetLocation(qw, 128, location, &actual));
    hr1(IWICMetadataQueryWriter_GetMetadataByName(qw, name, &value));
    hr1(IWICMetadataQueryWriter_SetMetadataByName(qw, name, &text));
    hr1(IWICMetadataQueryWriter_RemoveMetadataByName(qw, name));
    IEnumString *strings = NULL;
    hr1(IWICMetadataQueryWriter_GetEnumerator(qw, &strings));
    rel((IUnknown *)strings);

    IWICMetadataBlockReader *br = q((IUnknown *)frame, &KZIID_IWICMetadataBlockReader);
    IWICMetadataQueryReader *qr = NULL;
    hr1(IWICComponentFactory_CreateQueryReaderFromBlockReader(cf, br, &qr));
    rel((IUnknown *)qr);
    IWICMetadataBlockWriter *bw = q((IUnknown *)frame, &KZIID_IWICMetadataBlockWriter);
    IWICMetadataQueryWriter *qwb = NULL;
    hr1(IWICComponentFactory_CreateQueryWriterFromBlockWriter(cf, bw, &qwb));
    rel((IUnknown *)qwb);
    rel((IUnknown *)bw);
    rel((IUnknown *)br);
    hrline("wapimetaquery");
done:
    rel((IUnknown *)qw);
    rel((IUnknown *)cf);
    rel((IUnknown *)frame);
    rel((IUnknown *)encoder);
    rel((IUnknown *)stream);
}

/* wapidecoder: decoder and frame-decode methods. */
static void op_decoder(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapDecoder *decoder = NULL;
    encoded_decoder(&GUID_ContainerFormatPng, &stream, &decoder);
    if (!decoder) { out("wapidecoder missing\n"); return; }
    DWORD capability = 0;
    GUID container;
    IWICBitmapDecoderInfo *info = NULL;
    IWICPalette *palette = NULL;
    IWICMetadataQueryReader *qr = NULL;
    IWICBitmapSource *preview = NULL, *thumbnail = NULL;
    IWICColorContext *contexts[2] = { NULL, NULL };
    UINT actual = 0, frames = 0;
    hr1(IWICBitmapDecoder_QueryCapability(decoder, stream, &capability));
    hr1(IWICBitmapDecoder_GetContainerFormat(decoder, &container));
    hr1(IWICBitmapDecoder_GetDecoderInfo(decoder, &info));
    rel((IUnknown *)info);
    IWICImagingFactory_CreatePalette(fac, &palette);
    hr1(IWICBitmapDecoder_CopyPalette(decoder, palette));
    rel((IUnknown *)palette);
    hr1(IWICBitmapDecoder_GetMetadataQueryReader(decoder, &qr));
    rel((IUnknown *)qr);
    hr1(IWICBitmapDecoder_GetPreview(decoder, &preview));
    rel((IUnknown *)preview);
    hr1(IWICBitmapDecoder_GetColorContexts(decoder, 2, contexts, &actual));
    rel((IUnknown *)contexts[0]);
    rel((IUnknown *)contexts[1]);
    hr1(IWICBitmapDecoder_GetThumbnail(decoder, &thumbnail));
    rel((IUnknown *)thumbnail);
    hr1(IWICBitmapDecoder_GetFrameCount(decoder, &frames));
    IWICBitmapFrameDecode *frame = NULL;
    hr1(IWICBitmapDecoder_GetFrame(decoder, 0, &frame));
    if (frame) {
        IWICMetadataQueryReader *fqr = NULL;
        IWICBitmapSource *fthumb = NULL;
        IWICColorContext *fctx[2] = { NULL, NULL };
        UINT facount = 0;
        hr1(IWICBitmapFrameDecode_GetMetadataQueryReader(frame, &fqr));
        rel((IUnknown *)fqr);
        hr1(IWICBitmapFrameDecode_GetColorContexts(frame, 2, fctx, &facount));
        rel((IUnknown *)fctx[0]);
        rel((IUnknown *)fctx[1]);
        hr1(IWICBitmapFrameDecode_GetThumbnail(frame, &fthumb));
        rel((IUnknown *)fthumb);
    }
    IWICBitmapDecoder *fresh = NULL;
    IWICImagingFactory_CreateDecoder(fac, &GUID_ContainerFormatPng, NULL, &fresh);
    IStream *empty = memstream();
    hr1(IWICBitmapDecoder_Initialize(fresh, empty, WICDecodeMetadataCacheOnLoad));
    rel((IUnknown *)empty);
    rel((IUnknown *)fresh);
    hrline("wapidecoder");
    rel((IUnknown *)frame);
    rel((IUnknown *)decoder);
    rel((IUnknown *)stream);
}

/* wapiencoder: encoder and frame-encode methods in the valid write sequence. */
static void op_encoder(void) {
    if (!init()) return;
    IStream *stream = memstream();
    IWICBitmapEncoder *encoder = NULL;
    if (FAILED(IWICImagingFactory_CreateEncoder(fac, &GUID_ContainerFormatPng, NULL, &encoder))) { out("wapiencoder missing\n"); rel((IUnknown *)stream); return; }
    hr1(IWICBitmapEncoder_Initialize(encoder, stream, WICBitmapEncoderNoCache));
    GUID container;
    IWICBitmapEncoderInfo *info = NULL;
    hr1(IWICBitmapEncoder_GetContainerFormat(encoder, &container));
    hr1(IWICBitmapEncoder_GetEncoderInfo(encoder, &info));
    rel((IUnknown *)info);
    IWICBitmap *bitmap = make_bitmap(2, 2);
    IWICPalette *palette = NULL;
    IWICImagingFactory_CreatePalette(fac, &palette);
    hr1(IWICBitmapEncoder_SetPalette(encoder, palette));
    hr1(IWICBitmapEncoder_SetThumbnail(encoder, (IWICBitmapSource *)bitmap));
    hr1(IWICBitmapEncoder_SetPreview(encoder, (IWICBitmapSource *)bitmap));
    IWICColorContext *ctx = NULL;
    IWICImagingFactory_CreateColorContext(fac, &ctx);
    IWICColorContext_InitializeFromExifColorSpace(ctx, 1);
    IWICColorContext *contexts[1] = { ctx };
    hr1(IWICBitmapEncoder_SetColorContexts(encoder, 1, contexts));
    IWICMetadataQueryWriter *eqw = NULL;
    hr1(IWICBitmapEncoder_GetMetadataQueryWriter(encoder, &eqw));
    rel((IUnknown *)eqw);

    IWICBitmapFrameEncode *frame = NULL;
    IPropertyBag2 *bag = NULL;
    hr1(IWICBitmapEncoder_CreateNewFrame(encoder, &frame, &bag));
    hr1(IWICBitmapFrameEncode_Initialize(frame, bag));
    hr1(IWICBitmapFrameEncode_SetSize(frame, 2, 2));
    hr1(IWICBitmapFrameEncode_SetResolution(frame, 96.0, 96.0));
    GUID format = GUID_WICPixelFormat32bppBGRA;
    hr1(IWICBitmapFrameEncode_SetPixelFormat(frame, &format));
    unsigned char pixels[16] = { 0 };
    hr1(IWICBitmapFrameEncode_WritePixels(frame, 2, 8, sizeof pixels, pixels));
    hr1(IWICBitmapFrameEncode_WriteSource(frame, (IWICBitmapSource *)bitmap, NULL));
    hr1(IWICBitmapFrameEncode_SetPalette(frame, palette));
    hr1(IWICBitmapFrameEncode_SetThumbnail(frame, (IWICBitmapSource *)bitmap));
    hr1(IWICBitmapFrameEncode_SetColorContexts(frame, 1, contexts));
    IWICMetadataQueryWriter *fqw = NULL;
    hr1(IWICBitmapFrameEncode_GetMetadataQueryWriter(frame, &fqw));
    rel((IUnknown *)fqw);
    hr1(IWICBitmapFrameEncode_Commit(frame));
    hr1(IWICBitmapEncoder_Commit(encoder));
    hrline("wapiencoder");
    rel((IUnknown *)bag);
    rel((IUnknown *)frame);
    rel((IUnknown *)ctx);
    rel((IUnknown *)palette);
    rel((IUnknown *)bitmap);
    rel((IUnknown *)encoder);
    rel((IUnknown *)stream);
}

/* wapitransform: frame bitmap-source transform, progressive levels and stream-provider methods. */
static void op_transform(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapDecoder *decoder = NULL;
    encoded_decoder(&GUID_ContainerFormatPng, &stream, &decoder);
    IWICBitmapFrameDecode *frame = NULL;
    if (decoder) IWICBitmapDecoder_GetFrame(decoder, 0, &frame);
    KZIWICBitmapSourceTransform *st = frame ? q((IUnknown *)frame, &KZIID_IWICBitmapSourceTransform) : NULL;
    KZIWICProgressiveLevelControl *pl = frame ? q((IUnknown *)frame, &KZIID_IWICProgressiveLevelControl) : NULL;
    IWICStreamProvider *sp = frame ? q((IUnknown *)frame, &KZIID_IWICStreamProvider) : NULL;
    if (!st || !pl || !sp) { out("wapitransform missing\n"); goto done; }
    UINT w = 1, h = 1;
    GUID format = GUID_WICPixelFormat32bppBGRA;
    BOOL supported = 0;
    unsigned char pixels[64] = { 0 };
    hr1(KZIWICBitmapSourceTransform_GetClosestSize(st, &w, &h));
    hr1(KZIWICBitmapSourceTransform_GetClosestPixelFormat(st, &format));
    hr1(KZIWICBitmapSourceTransform_DoesSupportTransform(st, WICBitmapTransformRotate0, &supported));
    hr1(KZIWICBitmapSourceTransform_CopyPixels(st, NULL, 2, 2, &format, WICBitmapTransformRotate0, 8, sizeof pixels, pixels));

    UINT levels = 0, current = 0;
    hr1(KZIWICProgressiveLevelControl_GetLevelCount(pl, &levels));
    hr1(KZIWICProgressiveLevelControl_GetCurrentLevel(pl, &current));
    hr1(KZIWICProgressiveLevelControl_SetCurrentLevel(pl, 0));

    IStream *provider_stream = NULL;
    DWORD options = 0;
    GUID vendor;
    hr1(IWICStreamProvider_GetStream(sp, &provider_stream));
    rel((IUnknown *)provider_stream);
    hr1(IWICStreamProvider_GetPersistOptions(sp, &options));
    hr1(IWICStreamProvider_GetPreferredVendorGUID(sp, &vendor));
    hr1(IWICStreamProvider_RefreshStream(sp));
    hrline("wapitransform");
done:
    rel((IUnknown *)sp);
    rel((IUnknown *)pl);
    rel((IUnknown *)st);
    rel((IUnknown *)frame);
    rel((IUnknown *)decoder);
    rel((IUnknown *)stream);
}

/* wapidds: DDS decoder, frame decoder and encoder methods. */
static void op_dds(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapDecoder *decoder = NULL;
    encoded_decoder(&GUID_ContainerFormatDds, &stream, &decoder);
    IWICDdsDecoder *dds = decoder ? q((IUnknown *)decoder, &IID_IWICDdsDecoder) : NULL;
    if (!dds) { out("wapidds missing\n"); goto done_decode; }
    WICDdsParameters parameters;
    ZeroMemory(&parameters, sizeof parameters);
    hr1(IWICDdsDecoder_GetParameters(dds, &parameters));
    IWICBitmapFrameDecode *baseframe = NULL;
    hr1(IWICDdsDecoder_GetFrame(dds, 0, 0, 0, &baseframe));
    if (!baseframe) IWICBitmapDecoder_GetFrame(decoder, 0, &baseframe);
    IWICDdsFrameDecode *df = baseframe ? q((IUnknown *)baseframe, &IID_IWICDdsFrameDecode) : NULL;
    if (df) {
        UINT bw = 0, bh = 0;
        WICDdsFormatInfo finfo;
        unsigned char blocks[1024] = { 0 };
        hr1(IWICDdsFrameDecode_GetSizeInBlocks(df, &bw, &bh));
        hr1(IWICDdsFrameDecode_GetFormatInfo(df, &finfo));
        hr1(IWICDdsFrameDecode_CopyBlocks(df, NULL, 64, sizeof blocks, blocks));
        rel((IUnknown *)df);
    }
    rel((IUnknown *)baseframe);

    IStream *outstream = memstream();
    IWICBitmapEncoder *encoder = NULL;
    IWICImagingFactory_CreateEncoder(fac, &GUID_ContainerFormatDds, NULL, &encoder);
    if (encoder) IWICBitmapEncoder_Initialize(encoder, outstream, WICBitmapEncoderNoCache);
    IWICDdsEncoder *de = encoder ? q((IUnknown *)encoder, &IID_IWICDdsEncoder) : NULL;
    if (de) {
        WICDdsParameters set = { 2, 2, 1, 1, 1, DXGI_FORMAT_B8G8R8A8_UNORM, WICDdsTexture2D, WICDdsAlphaModeStraight };
        WICDdsParameters actual;
        IWICBitmapFrameEncode *newframe = NULL;
        UINT arrayindex = 0, mip = 0, slice = 0;
        hr1(IWICDdsEncoder_SetParameters(de, &set));
        hr1(IWICDdsEncoder_GetParameters(de, &actual));
        hr1(IWICDdsEncoder_CreateNewFrame(de, &newframe, &arrayindex, &mip, &slice));
        rel((IUnknown *)newframe);
        rel((IUnknown *)de);
    }
    rel((IUnknown *)encoder);
    rel((IUnknown *)outstream);
    hrline("wapidds");
done_decode:
    rel((IUnknown *)dds);
    rel((IUnknown *)decoder);
    rel((IUnknown *)stream);
}

/* wapijpeg: JPEG frame decode/encode and planar frame methods. */
static void op_jpeg(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapDecoder *decoder = NULL;
    encoded_decoder(&GUID_ContainerFormatJpeg, &stream, &decoder);
    IWICBitmapFrameDecode *frame = NULL;
    if (decoder) IWICBitmapDecoder_GetFrame(decoder, 0, &frame);
    KZIWICJpegFrameDecode *jd = frame ? q((IUnknown *)frame, &KZIID_IWICJpegFrameDecode) : NULL;
    if (!jd) { out("wapijpeg missing\n"); goto done_decode; }
    BOOL supported = 0;
    KZDXGIJpegACHuffmanTable acht; KZDXGIJpegDCHuffmanTable dcht;
    KZDXGIJpegQuantizationTable quant;
    KZWICJpegFrameHeader frameheader;
    KZWICJpegScanHeader scanheader;
    unsigned char scan[2048] = { 0 }, minimal[2048] = { 0 };
    UINT actual = 0, minimalactual = 0;
    hr1(KZIWICJpegFrameDecode_DoesSupportIndexing(jd, &supported));
    hr1(KZIWICJpegFrameDecode_SetIndexing(jd, KZWICJpegIndexingOptionsGenerateOnDemand, 1));
    hr1(KZIWICJpegFrameDecode_ClearIndexing(jd));
    hr1(KZIWICJpegFrameDecode_GetAcHuffmanTable(jd, 0, 0, &acht));
    hr1(KZIWICJpegFrameDecode_GetDcHuffmanTable(jd, 0, 0, &dcht));
    hr1(KZIWICJpegFrameDecode_GetQuantizationTable(jd, 0, 0, &quant));
    hr1(KZIWICJpegFrameDecode_GetFrameHeader(jd, &frameheader));
    hr1(KZIWICJpegFrameDecode_GetScanHeader(jd, 0, &scanheader));
    hr1(KZIWICJpegFrameDecode_CopyScan(jd, 0, 0, sizeof scan, scan, &actual));
    hr1(KZIWICJpegFrameDecode_CopyMinimalStream(jd, 0, sizeof minimal, minimal, &minimalactual));

    KZIWICPlanarBitmapSourceTransform *pt = q((IUnknown *)frame, &KZIID_IWICPlanarBitmapSourceTransform);
    if (pt) {
        GUID formats[3] = { GUID_WICPixelFormat8bppY, GUID_WICPixelFormat8bppCb, GUID_WICPixelFormat8bppCr };
        KZWICBitmapPlaneDescription desc[3];
        for (int i = 0; i < 3; i++) {
            desc[i].Format = formats[i];
            desc[i].Width = 2;
            desc[i].Height = 2;
        }
        UINT width = 2, height = 2;
        BOOL psupport = 0;
        unsigned char y[16] = { 0 }, cb[16] = { 0 }, cr[16] = { 0 };
        KZWICBitmapPlane planes[3] = {
            { formats[0], y, 2, sizeof y },
            { formats[1], cb, 2, sizeof cb },
            { formats[2], cr, 2, sizeof cr },
        };
        hr1(KZIWICPlanarBitmapSourceTransform_DoesSupportTransform(pt, &width, &height, WICBitmapTransformRotate0, KZWICPlanarOptionsDefault, formats, desc, 3, &psupport));
        hr1(KZIWICPlanarBitmapSourceTransform_CopyPixels(pt, NULL, 2, 2, WICBitmapTransformRotate0, KZWICPlanarOptionsDefault, planes, 3));
        rel((IUnknown *)pt);
    }
    rel((IUnknown *)jd);
    rel((IUnknown *)frame);
    rel((IUnknown *)decoder);
    rel((IUnknown *)stream);

    IStream *outstream = NULL;
    IWICBitmapEncoder *encoder = NULL;
    IWICBitmapFrameEncode *eframe = NULL;
    encode_frame(&GUID_ContainerFormatJpeg, &outstream, &encoder, &eframe);
    KZIWICJpegFrameEncode *je = eframe ? q((IUnknown *)eframe, &KZIID_IWICJpegFrameEncode) : NULL;
    KZIWICPlanarBitmapFrameEncode *pe = eframe ? q((IUnknown *)eframe, &KZIID_IWICPlanarBitmapFrameEncode) : NULL;
    if (!je || !pe) { out("wapijpeg missing\n"); goto done_encode; }
    hr1(KZIWICJpegFrameEncode_GetAcHuffmanTable(je, 0, 0, &acht));
    hr1(KZIWICJpegFrameEncode_GetDcHuffmanTable(je, 0, 0, &dcht));
    hr1(KZIWICJpegFrameEncode_GetQuantizationTable(je, 0, 0, &quant));
    hr1(KZIWICJpegFrameEncode_WriteScan(je, sizeof scan, scan));

    unsigned char y[16] = { 0 }, cb[16] = { 0 }, cr[16] = { 0 };
    GUID formats[3] = { GUID_WICPixelFormat8bppY, GUID_WICPixelFormat8bppCb, GUID_WICPixelFormat8bppCr };
    KZWICBitmapPlane planes[3] = {
        { formats[0], y, 2, sizeof y },
        { formats[1], cb, 2, sizeof cb },
        { formats[2], cr, 2, sizeof cr },
    };
    hr1(KZIWICPlanarBitmapFrameEncode_WritePixels(pe, 2, planes, 3));
    IWICBitmap *bitmap = make_bitmap(2, 2);
    IWICBitmapSource *sources[1] = { (IWICBitmapSource *)bitmap };
    hr1(KZIWICPlanarBitmapFrameEncode_WriteSource(pe, sources, 1, NULL));
    rel((IUnknown *)bitmap);
    hrline("wapijpeg");
done_encode:
    rel((IUnknown *)pe);
    rel((IUnknown *)je);
    rel((IUnknown *)eframe);
    rel((IUnknown *)encoder);
    rel((IUnknown *)outstream);
    return;
done_decode:
    rel((IUnknown *)jd);
    rel((IUnknown *)frame);
    rel((IUnknown *)decoder);
    rel((IUnknown *)stream);
}

/* wapifastpersist: fast metadata encoder and metadata persist-stream methods. */
static void op_fastpersist(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapDecoder *decoder = NULL;
    encoded_decoder(&GUID_ContainerFormatTiff, &stream, &decoder);
    IWICBitmapFrameDecode *frame = NULL;
    if (decoder) IWICBitmapDecoder_GetFrame(decoder, 0, &frame);
    IWICFastMetadataEncoder *fast = NULL;
    if (frame) IWICImagingFactory_CreateFastMetadataEncoderFromFrameDecode(fac, frame, &fast);
    IWICComponentFactory *cf = component_factory();
    IWICMetadataWriter *writer = text_writer(cf);
    IWICPersistStream *persist = writer ? q((IUnknown *)writer, &KZIID_IWICPersistStream) : NULL;
    if (!fast || !persist) { out("wapifastpersist missing\n"); goto done; }
    IWICMetadataQueryWriter *qw = NULL;
    hr1(IWICFastMetadataEncoder_GetMetadataQueryWriter(fast, &qw));
    rel((IUnknown *)qw);
    hr1(IWICFastMetadataEncoder_Commit(fast));
    IStream *memory = memstream();
    hr1(IWICPersistStream_LoadEx(persist, memory, NULL, 0));
    hr1(IWICPersistStream_SaveEx(persist, memory, 0, TRUE));
    rel((IUnknown *)memory);
    hrline("wapifastpersist");
done:
    rel((IUnknown *)persist);
    rel((IUnknown *)writer);
    rel((IUnknown *)cf);
    rel((IUnknown *)fast);
    rel((IUnknown *)frame);
    rel((IUnknown *)decoder);
    rel((IUnknown *)stream);
}

/* wapitoneplanar: Windows 11 tone mapper creation/initialization and planar format conversion. */
static void op_toneplanar(void) {
    if (!init()) return;
    KZIWICImagingFactory3 *factory3 = q((IUnknown *)fac, &KZIID_IWICImagingFactory3);
    IWICBitmap *bitmap = make_bitmap(2, 2);
    if (!factory3 || !bitmap) { out("wapitoneplanar missing\n"); goto done; }
    KZIWICBitmapToneMapper *mapper = NULL;
    hr1(factory3->lpVtbl->CreateBitmapToneMapper(factory3, &mapper));
    if (mapper) {
        hr1(mapper->lpVtbl->InitializeForHdrTarget(mapper, (IWICBitmapSource *)bitmap, &GUID_WICPixelFormat128bppRGBAFloat, 1000.0f, 203.0f, 1));
        rel((IUnknown *)mapper);
    }
    mapper = NULL;
    hr1(factory3->lpVtbl->CreateBitmapToneMapper(factory3, &mapper));
    if (mapper) {
        hr1(mapper->lpVtbl->InitializeForSdrTarget(mapper, (IWICBitmapSource *)bitmap, &GUID_WICPixelFormat32bppBGRA, 1));
        rel((IUnknown *)mapper);
    }

    IWICFormatConverter *converter = NULL;
    IWICImagingFactory_CreateFormatConverter(fac, &converter);
    KZIWICPlanarFormatConverter *planar = converter ? q((IUnknown *)converter, &KZIID_IWICPlanarFormatConverter) : NULL;
    if (planar) {
        GUID formats[1] = { GUID_WICPixelFormat8bppY };
        BOOL can = 0;
        hr1(planar->lpVtbl->CanConvert(planar, formats, 1, &GUID_WICPixelFormat32bppBGRA, &can));
        IWICBitmap *planebitmap = make_bitmap(2, 2);
        IWICBitmapSource *planes[1] = { (IWICBitmapSource *)planebitmap };
        hr1(planar->lpVtbl->Initialize(planar, planes, 1, &GUID_WICPixelFormat32bppBGRA, WICBitmapDitherTypeNone, NULL, 0.0, WICBitmapPaletteTypeCustom));
        rel((IUnknown *)planebitmap);
        rel((IUnknown *)planar);
    }
    rel((IUnknown *)converter);
    hrline("wapitoneplanar");
done:
    rel((IUnknown *)bitmap);
    rel((IUnknown *)factory3);
}

/* wapidisplay: WMPhoto's extended source transform and display adaptation control. */
static void op_display(void) {
    if (!init()) return;
    IStream *stream = NULL;
    IWICBitmapDecoder *decoder = NULL;
    encoded_decoder(&GUID_ContainerFormatWmp, &stream, &decoder);
    IWICBitmapFrameDecode *frame = NULL;
    if (decoder) IWICBitmapDecoder_GetFrame(decoder, 0, &frame);
    KZIWICBitmapSourceTransform2 *st2 = frame ? q((IUnknown *)frame, &KZIID_IWICBitmapSourceTransform2) : NULL;
    KZIWICDisplayAdaptationControl *display = frame ? q((IUnknown *)frame, &KZIID_IWICDisplayAdaptationControl) : NULL;
    if (!st2 || !display) { out("wapidisplay missing\n"); goto done; }

    IWICColorContext *contexts[2] = { NULL, NULL };
    UINT actual = 0;
    hr1(st2->lpVtbl->GetColorContextsForPixelFormat(st2, &GUID_WICPixelFormat32bppBGRA, 2, contexts, &actual));
    rel((IUnknown *)contexts[0]);
    rel((IUnknown *)contexts[1]);

    BOOL supported = 0;
    float luminance = 0.0f;
    hr1(display->lpVtbl->DoesSupportChangingMaxLuminance(display, &GUID_WICPixelFormat32bppBGRA, &supported));
    hr1(display->lpVtbl->SetDisplayMaxLuminance(display, 1000.0f));
    hr1(display->lpVtbl->GetDisplayMaxLuminance(display, &luminance));
    hrline("wapidisplay");

done:
    rel((IUnknown *)display);
    rel((IUnknown *)st2);
    rel((IUnknown *)frame);
    rel((IUnknown *)decoder);
    rel((IUnknown *)stream);
}

static void reset(void) {
}

static const struct kz_op wicapi_ops[] = {
    { "wapifactory", op_factory },
    { "wapiexports", op_exports },
    { "wapibitmap", op_bitmap },
    { "wapipalette", op_palette },
    { "wapistream", op_stream },
    { "wapicolor", op_color },
    { "wapicomponent", op_component },
    { "wapiformatinfo", op_formatinfo },
    { "wapimetainfo", op_metainfo },
    { "wapimetadata", op_metadata },
    { "wapimetablock", op_metablock },
    { "wapimetaquery", op_metaquery },
    { "wapidecoder", op_decoder },
    { "wapiencoder", op_encoder },
    { "wapitransform", op_transform },
    { "wapidds", op_dds },
    { "wapijpeg", op_jpeg },
    { "wapifastpersist", op_fastpersist },
    { "wapitoneplanar", op_toneplanar },
    { "wapidisplay", op_display },
    { 0 },
};
const struct kz_api wicapi_api = { "wicapi", wicapi_ops, reset };
