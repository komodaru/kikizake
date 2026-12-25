/* Manual declarations for WIC interfaces missing from the mingw-w64 headers used by the
 * executor build. They are ABI declarations only: the objects are always Windows' own. */
#ifndef KZ_WICAPI_MODERN_H
#define KZ_WICAPI_MODERN_H

#define KZ_IUNKNOWN_METHODS(T) \
    HRESULT (STDMETHODCALLTYPE *QueryInterface)(T *This, REFIID riid, void **ppvObject); \
    ULONG (STDMETHODCALLTYPE *AddRef)(T *This); \
    ULONG (STDMETHODCALLTYPE *Release)(T *This)

/* Present in the Windows SDK and current mingw-w64, missing from the CI version. */
#ifndef IWICStreamProvider_GetStream
typedef struct IWICStreamProvider IWICStreamProvider;
typedef struct IWICStreamProviderVtbl {
    KZ_IUNKNOWN_METHODS(IWICStreamProvider);
    HRESULT (STDMETHODCALLTYPE *GetStream)(IWICStreamProvider *,IStream **);
    HRESULT (STDMETHODCALLTYPE *GetPersistOptions)(IWICStreamProvider *,DWORD *);
    HRESULT (STDMETHODCALLTYPE *GetPreferredVendorGUID)(IWICStreamProvider *,GUID *);
    HRESULT (STDMETHODCALLTYPE *RefreshStream)(IWICStreamProvider *);
} IWICStreamProviderVtbl;
struct IWICStreamProvider { const IWICStreamProviderVtbl *lpVtbl; };
#define IWICStreamProvider_GetStream(p,s) (p)->lpVtbl->GetStream(p,s)
#define IWICStreamProvider_GetPersistOptions(p,o) (p)->lpVtbl->GetPersistOptions(p,o)
#define IWICStreamProvider_GetPreferredVendorGUID(p,g) (p)->lpVtbl->GetPreferredVendorGUID(p,g)
#define IWICStreamProvider_RefreshStream(p) (p)->lpVtbl->RefreshStream(p)
#endif

typedef int KZWICPlanarOptions;
enum { KZWICPlanarOptionsDefault = 0, KZWICPlanarOptionsPreserveSubsampling = 1 };
typedef int KZWICJpegIndexingOptions;
enum { KZWICJpegIndexingOptionsGenerateOnDemand = 0, KZWICJpegIndexingOptionsGenerateOnLoad = 1 };
typedef int KZWICJpegTransferMatrix;
typedef int KZWICJpegScanType;
typedef UINT KZWICBitmapToneMappingMode;

typedef struct { BYTE CodeCounts[12]; BYTE CodeValues[12]; } KZDXGIJpegDCHuffmanTable;
typedef struct { BYTE CodeCounts[16]; BYTE CodeValues[162]; } KZDXGIJpegACHuffmanTable;
typedef struct { BYTE Elements[64]; } KZDXGIJpegQuantizationTable;
typedef struct { WICPixelFormatGUID Format; UINT Width; UINT Height; } KZWICBitmapPlaneDescription;
typedef struct { WICPixelFormatGUID Format; BYTE *pbBuffer; UINT cbStride; UINT cbBufferSize; } KZWICBitmapPlane;
typedef struct {
    UINT Width, Height;
    KZWICJpegTransferMatrix TransferMatrix;
    KZWICJpegScanType ScanType;
    UINT cComponents;
    DWORD ComponentIdentifiers, SampleFactors, QuantizationTableIndices;
} KZWICJpegFrameHeader;
typedef struct {
    UINT cComponents, RestartInterval;
    DWORD ComponentSelectors, HuffmanTableIndices;
    BYTE StartSpectralSelection, EndSpectralSelection, SuccessiveApproximationHigh, SuccessiveApproximationLow;
} KZWICJpegScanHeader;

typedef struct KZIWICBitmapSourceTransform KZIWICBitmapSourceTransform;
typedef struct KZIWICBitmapSourceTransformVtbl {
    KZ_IUNKNOWN_METHODS(KZIWICBitmapSourceTransform);
    HRESULT (STDMETHODCALLTYPE *CopyPixels)(KZIWICBitmapSourceTransform *This, const WICRect *prc, UINT uiWidth, UINT uiHeight, WICPixelFormatGUID *pguidDstFormat, WICBitmapTransformOptions dstTransform, UINT nStride, UINT cbBufferSize, BYTE *pbBuffer);
    HRESULT (STDMETHODCALLTYPE *GetClosestSize)(KZIWICBitmapSourceTransform *This, UINT *puiWidth, UINT *puiHeight);
    HRESULT (STDMETHODCALLTYPE *GetClosestPixelFormat)(KZIWICBitmapSourceTransform *This, WICPixelFormatGUID *pguidDstFormat);
    HRESULT (STDMETHODCALLTYPE *DoesSupportTransform)(KZIWICBitmapSourceTransform *This, WICBitmapTransformOptions dstTransform, BOOL *pfIsSupported);
} KZIWICBitmapSourceTransformVtbl;
struct KZIWICBitmapSourceTransform { const KZIWICBitmapSourceTransformVtbl *lpVtbl; };

typedef struct KZIWICProgressiveLevelControl KZIWICProgressiveLevelControl;
typedef struct KZIWICProgressiveLevelControlVtbl {
    KZ_IUNKNOWN_METHODS(KZIWICProgressiveLevelControl);
    HRESULT (STDMETHODCALLTYPE *GetLevelCount)(KZIWICProgressiveLevelControl *This, UINT *pcLevels);
    HRESULT (STDMETHODCALLTYPE *GetCurrentLevel)(KZIWICProgressiveLevelControl *This, UINT *pnLevel);
    HRESULT (STDMETHODCALLTYPE *SetCurrentLevel)(KZIWICProgressiveLevelControl *This, UINT nLevel);
} KZIWICProgressiveLevelControlVtbl;
struct KZIWICProgressiveLevelControl { const KZIWICProgressiveLevelControlVtbl *lpVtbl; };

typedef struct KZIWICPlanarBitmapSourceTransform KZIWICPlanarBitmapSourceTransform;
typedef struct KZIWICPlanarBitmapSourceTransformVtbl {
    KZ_IUNKNOWN_METHODS(KZIWICPlanarBitmapSourceTransform);
    HRESULT (STDMETHODCALLTYPE *DoesSupportTransform)(KZIWICPlanarBitmapSourceTransform *This, UINT *puiWidth, UINT *puiHeight, WICBitmapTransformOptions dstTransform, KZWICPlanarOptions dstPlanarOptions, const WICPixelFormatGUID *pguidDstFormats, KZWICBitmapPlaneDescription *pPlaneDescriptions, UINT cPlanes, BOOL *pfIsSupported);
    HRESULT (STDMETHODCALLTYPE *CopyPixels)(KZIWICPlanarBitmapSourceTransform *This, const WICRect *prcSource, UINT uiWidth, UINT uiHeight, WICBitmapTransformOptions dstTransform, KZWICPlanarOptions dstPlanarOptions, const KZWICBitmapPlane *pDstPlanes, UINT cPlanes);
} KZIWICPlanarBitmapSourceTransformVtbl;
struct KZIWICPlanarBitmapSourceTransform { const KZIWICPlanarBitmapSourceTransformVtbl *lpVtbl; };

typedef struct KZIWICPlanarBitmapFrameEncode KZIWICPlanarBitmapFrameEncode;
typedef struct KZIWICPlanarBitmapFrameEncodeVtbl {
    KZ_IUNKNOWN_METHODS(KZIWICPlanarBitmapFrameEncode);
    HRESULT (STDMETHODCALLTYPE *WritePixels)(KZIWICPlanarBitmapFrameEncode *This, UINT lineCount, KZWICBitmapPlane *pPlanes, UINT cPlanes);
    HRESULT (STDMETHODCALLTYPE *WriteSource)(KZIWICPlanarBitmapFrameEncode *This, IWICBitmapSource **ppPlanes, UINT cPlanes, WICRect *prcSource);
} KZIWICPlanarBitmapFrameEncodeVtbl;
struct KZIWICPlanarBitmapFrameEncode { const KZIWICPlanarBitmapFrameEncodeVtbl *lpVtbl; };

typedef struct KZIWICJpegFrameDecode KZIWICJpegFrameDecode;
typedef struct KZIWICJpegFrameDecodeVtbl {
    KZ_IUNKNOWN_METHODS(KZIWICJpegFrameDecode);
    HRESULT (STDMETHODCALLTYPE *DoesSupportIndexing)(KZIWICJpegFrameDecode *This, BOOL *pfIndexingSupported);
    HRESULT (STDMETHODCALLTYPE *SetIndexing)(KZIWICJpegFrameDecode *This, KZWICJpegIndexingOptions options, UINT horizontalIntervalSize);
    HRESULT (STDMETHODCALLTYPE *ClearIndexing)(KZIWICJpegFrameDecode *This);
    HRESULT (STDMETHODCALLTYPE *GetAcHuffmanTable)(KZIWICJpegFrameDecode *This, UINT scanIndex, UINT tableIndex, KZDXGIJpegACHuffmanTable *pAcHuffmanTable);
    HRESULT (STDMETHODCALLTYPE *GetDcHuffmanTable)(KZIWICJpegFrameDecode *This, UINT scanIndex, UINT tableIndex, KZDXGIJpegDCHuffmanTable *pDcHuffmanTable);
    HRESULT (STDMETHODCALLTYPE *GetQuantizationTable)(KZIWICJpegFrameDecode *This, UINT scanIndex, UINT tableIndex, KZDXGIJpegQuantizationTable *pQuantizationTable);
    HRESULT (STDMETHODCALLTYPE *GetFrameHeader)(KZIWICJpegFrameDecode *This, KZWICJpegFrameHeader *pFrameHeader);
    HRESULT (STDMETHODCALLTYPE *GetScanHeader)(KZIWICJpegFrameDecode *This, UINT scanIndex, KZWICJpegScanHeader *pScanHeader);
    HRESULT (STDMETHODCALLTYPE *CopyScan)(KZIWICJpegFrameDecode *This, UINT scanIndex, UINT scanOffset, UINT cbScanData, BYTE *pbScanData, UINT *pcbScanDataActual);
    HRESULT (STDMETHODCALLTYPE *CopyMinimalStream)(KZIWICJpegFrameDecode *This, UINT streamOffset, UINT cbStreamData, BYTE *pbStreamData, UINT *pcbStreamDataActual);
} KZIWICJpegFrameDecodeVtbl;
struct KZIWICJpegFrameDecode { const KZIWICJpegFrameDecodeVtbl *lpVtbl; };

typedef struct KZIWICJpegFrameEncode KZIWICJpegFrameEncode;
typedef struct KZIWICJpegFrameEncodeVtbl {
    KZ_IUNKNOWN_METHODS(KZIWICJpegFrameEncode);
    HRESULT (STDMETHODCALLTYPE *GetAcHuffmanTable)(KZIWICJpegFrameEncode *This, UINT scanIndex, UINT tableIndex, KZDXGIJpegACHuffmanTable *pAcHuffmanTable);
    HRESULT (STDMETHODCALLTYPE *GetDcHuffmanTable)(KZIWICJpegFrameEncode *This, UINT scanIndex, UINT tableIndex, KZDXGIJpegDCHuffmanTable *pDcHuffmanTable);
    HRESULT (STDMETHODCALLTYPE *GetQuantizationTable)(KZIWICJpegFrameEncode *This, UINT scanIndex, UINT tableIndex, KZDXGIJpegQuantizationTable *pQuantizationTable);
    HRESULT (STDMETHODCALLTYPE *WriteScan)(KZIWICJpegFrameEncode *This, UINT cbScanData, const BYTE *pbScanData);
} KZIWICJpegFrameEncodeVtbl;
struct KZIWICJpegFrameEncode { const KZIWICJpegFrameEncodeVtbl *lpVtbl; };

typedef struct KZIWICPlanarFormatConverter KZIWICPlanarFormatConverter;
typedef struct KZIWICPlanarFormatConverterVtbl {
    IWICBitmapSourceVtbl parent;
    HRESULT (STDMETHODCALLTYPE *Initialize)(KZIWICPlanarFormatConverter *This, IWICBitmapSource **ppPlanes, UINT cPlanes, REFWICPixelFormatGUID dstFormat, WICBitmapDitherType dither, IWICPalette *pIPalette, double alphaThresholdPercent, WICBitmapPaletteType paletteTranslate);
    HRESULT (STDMETHODCALLTYPE *CanConvert)(KZIWICPlanarFormatConverter *This, const WICPixelFormatGUID *pSrcPixelFormats, UINT cSrcPlanes, REFWICPixelFormatGUID dstPixelFormat, BOOL *pfCanConvert);
} KZIWICPlanarFormatConverterVtbl;
struct KZIWICPlanarFormatConverter { const KZIWICPlanarFormatConverterVtbl *lpVtbl; };

typedef struct KZIWICBitmapToneMapper KZIWICBitmapToneMapper;
typedef struct KZIWICBitmapToneMapperVtbl {
    IWICBitmapSourceVtbl parent;
    HRESULT (STDMETHODCALLTYPE *InitializeForHdrTarget)(KZIWICBitmapToneMapper *This, IWICBitmapSource *pIBitmapSource, REFWICPixelFormatGUID dstFormat, float maxLuminance, float sdrWhiteLevel, KZWICBitmapToneMappingMode toneMappingMode);
    HRESULT (STDMETHODCALLTYPE *InitializeForSdrTarget)(KZIWICBitmapToneMapper *This, IWICBitmapSource *pIBitmapSource, REFWICPixelFormatGUID dstFormat, KZWICBitmapToneMappingMode toneMappingMode);
} KZIWICBitmapToneMapperVtbl;
struct KZIWICBitmapToneMapper { const KZIWICBitmapToneMapperVtbl *lpVtbl; };

typedef struct KZIWICImagingFactory3 KZIWICImagingFactory3;
typedef struct KZIWICImagingFactory3Vtbl {
    IWICImagingFactory2Vtbl parent;
    HRESULT (STDMETHODCALLTYPE *CreateBitmapToneMapper)(KZIWICImagingFactory3 *This, KZIWICBitmapToneMapper **ppIBitmapToneMapper);
} KZIWICImagingFactory3Vtbl;
struct KZIWICImagingFactory3 { const KZIWICImagingFactory3Vtbl *lpVtbl; };

typedef struct KZIWICBitmapSourceTransform2 KZIWICBitmapSourceTransform2;
typedef struct KZIWICBitmapSourceTransform2Vtbl {
    KZIWICBitmapSourceTransformVtbl parent;
    HRESULT (STDMETHODCALLTYPE *GetColorContextsForPixelFormat)(KZIWICBitmapSourceTransform2 *This, REFWICPixelFormatGUID pguidDstFormat, UINT cCount, IWICColorContext **ppIColorContexts, UINT *pcActualCount);
} KZIWICBitmapSourceTransform2Vtbl;
struct KZIWICBitmapSourceTransform2 { const KZIWICBitmapSourceTransform2Vtbl *lpVtbl; };

typedef struct KZIWICDisplayAdaptationControl KZIWICDisplayAdaptationControl;
typedef struct KZIWICDisplayAdaptationControlVtbl {
    KZ_IUNKNOWN_METHODS(KZIWICDisplayAdaptationControl);
    HRESULT (STDMETHODCALLTYPE *DoesSupportChangingMaxLuminance)(KZIWICDisplayAdaptationControl *This, REFWICPixelFormatGUID guidDstFormat, BOOL *pfSupported);
    HRESULT (STDMETHODCALLTYPE *SetDisplayMaxLuminance)(KZIWICDisplayAdaptationControl *This, float maxLuminance);
    HRESULT (STDMETHODCALLTYPE *GetDisplayMaxLuminance)(KZIWICDisplayAdaptationControl *This, float *pfMaxLuminance);
} KZIWICDisplayAdaptationControlVtbl;
struct KZIWICDisplayAdaptationControl { const KZIWICDisplayAdaptationControlVtbl *lpVtbl; };

#define KZGUIDDEF(name, a, b, c, d0, d1, d2, d3, d4, d5, d6, d7) \
    static const GUID name = { a, b, c, { d0, d1, d2, d3, d4, d5, d6, d7 } }
KZGUIDDEF(KZIID_IWICBitmapSourceTransform, 0x3b16811b, 0x6a43, 0x4ec9, 0xb7, 0x13, 0x3d, 0x5a, 0x0c, 0x13, 0xb9, 0x40);
KZGUIDDEF(KZIID_IWICProgressiveLevelControl, 0xdaac296f, 0x7aa5, 0x4dbf, 0x8d, 0x15, 0x22, 0x5c, 0x59, 0x76, 0xf8, 0x91);
KZGUIDDEF(KZIID_IWICPlanarBitmapSourceTransform, 0x3aff9cce, 0xbe95, 0x4303, 0xb9, 0x27, 0xe7, 0xd1, 0x6f, 0xf4, 0xa6, 0x13);
KZGUIDDEF(KZIID_IWICPlanarBitmapFrameEncode, 0xf928b7b8, 0x2221, 0x40c1, 0xb7, 0x2e, 0x7e, 0x82, 0xf1, 0x97, 0x4d, 0x1a);
KZGUIDDEF(KZIID_IWICJpegFrameDecode, 0x8939f66e, 0xc46a, 0x4c21, 0xa9, 0xd1, 0x98, 0xb3, 0x27, 0xce, 0x16, 0x79);
KZGUIDDEF(KZIID_IWICJpegFrameEncode, 0x2f0c601f, 0xd2c6, 0x468c, 0xab, 0xfa, 0x49, 0x49, 0x5d, 0x98, 0x3e, 0xd1);
KZGUIDDEF(KZIID_IWICPlanarFormatConverter, 0xbebee9cb, 0x83b0, 0x4dcc, 0x81, 0x32, 0xb0, 0xaa, 0xa5, 0x5e, 0xac, 0x96);
KZGUIDDEF(KZIID_IWICImagingFactory3, 0x489b3d8b, 0x624a, 0x4258, 0xb6, 0x78, 0x7e, 0xec, 0xe7, 0x0f, 0x29, 0x9d);
KZGUIDDEF(KZIID_IWICBitmapToneMapper, 0x44728ded, 0x1edf, 0x4fe9, 0xb5, 0x0b, 0xc8, 0x9a, 0x26, 0x4c, 0x94, 0x39);
KZGUIDDEF(KZIID_IWICBitmapSourceTransform2, 0xc3373fdf, 0x6d39, 0x4e5f, 0x8e, 0x79, 0xbf, 0x40, 0xc0, 0xb7, 0xed, 0x77);
KZGUIDDEF(KZIID_IWICDisplayAdaptationControl, 0xde9d91d2, 0x70b4, 0x4f41, 0x83, 0x6c, 0x25, 0xfc, 0xd3, 0x96, 0x26, 0xd3);

#undef KZGUIDDEF

#define KZIWICBitmapSourceTransform_CopyPixels(T,a,b,c,d,e,f,g,h) (T)->lpVtbl->CopyPixels(T,a,b,c,d,e,f,g,h)
#define KZIWICBitmapSourceTransform_GetClosestSize(T,a,b) (T)->lpVtbl->GetClosestSize(T,a,b)
#define KZIWICBitmapSourceTransform_GetClosestPixelFormat(T,a) (T)->lpVtbl->GetClosestPixelFormat(T,a)
#define KZIWICBitmapSourceTransform_DoesSupportTransform(T,a,b) (T)->lpVtbl->DoesSupportTransform(T,a,b)
#define KZIWICProgressiveLevelControl_GetLevelCount(T,a) (T)->lpVtbl->GetLevelCount(T,a)
#define KZIWICProgressiveLevelControl_GetCurrentLevel(T,a) (T)->lpVtbl->GetCurrentLevel(T,a)
#define KZIWICProgressiveLevelControl_SetCurrentLevel(T,a) (T)->lpVtbl->SetCurrentLevel(T,a)
#define KZIWICPlanarBitmapSourceTransform_DoesSupportTransform(T,a,b,c,d,e,f,g,h) (T)->lpVtbl->DoesSupportTransform(T,a,b,c,d,e,f,g,h)
#define KZIWICPlanarBitmapSourceTransform_CopyPixels(T,a,b,c,d,e,f,g) (T)->lpVtbl->CopyPixels(T,a,b,c,d,e,f,g)
#define KZIWICPlanarBitmapFrameEncode_WritePixels(T,a,b,c) (T)->lpVtbl->WritePixels(T,a,b,c)
#define KZIWICPlanarBitmapFrameEncode_WriteSource(T,a,b,c) (T)->lpVtbl->WriteSource(T,a,b,c)
#define KZIWICJpegFrameDecode_DoesSupportIndexing(T,a) (T)->lpVtbl->DoesSupportIndexing(T,a)
#define KZIWICJpegFrameDecode_SetIndexing(T,a,b) (T)->lpVtbl->SetIndexing(T,a,b)
#define KZIWICJpegFrameDecode_ClearIndexing(T) (T)->lpVtbl->ClearIndexing(T)
#define KZIWICJpegFrameDecode_GetAcHuffmanTable(T,a,b,c) (T)->lpVtbl->GetAcHuffmanTable(T,a,b,c)
#define KZIWICJpegFrameDecode_GetDcHuffmanTable(T,a,b,c) (T)->lpVtbl->GetDcHuffmanTable(T,a,b,c)
#define KZIWICJpegFrameDecode_GetQuantizationTable(T,a,b,c) (T)->lpVtbl->GetQuantizationTable(T,a,b,c)
#define KZIWICJpegFrameDecode_GetFrameHeader(T,a) (T)->lpVtbl->GetFrameHeader(T,a)
#define KZIWICJpegFrameDecode_GetScanHeader(T,a,b) (T)->lpVtbl->GetScanHeader(T,a,b)
#define KZIWICJpegFrameDecode_CopyScan(T,a,b,c,d,e) (T)->lpVtbl->CopyScan(T,a,b,c,d,e)
#define KZIWICJpegFrameDecode_CopyMinimalStream(T,a,b,c,d) (T)->lpVtbl->CopyMinimalStream(T,a,b,c,d)
#define KZIWICJpegFrameEncode_GetAcHuffmanTable(T,a,b,c) (T)->lpVtbl->GetAcHuffmanTable(T,a,b,c)
#define KZIWICJpegFrameEncode_GetDcHuffmanTable(T,a,b,c) (T)->lpVtbl->GetDcHuffmanTable(T,a,b,c)
#define KZIWICJpegFrameEncode_GetQuantizationTable(T,a,b,c) (T)->lpVtbl->GetQuantizationTable(T,a,b,c)
#define KZIWICJpegFrameEncode_WriteScan(T,a,b) (T)->lpVtbl->WriteScan(T,a,b)
#define KZIWICPlanarFormatConverter_Initialize(T,a,b,c,d,e,f,g) (T)->lpVtbl->Initialize(T,a,b,c,d,e,f,g)
#define KZIWICPlanarFormatConverter_CanConvert(T,a,b,c,d) (T)->lpVtbl->CanConvert(T,a,b,c,d)


#endif
