"""Direct x86 Media Foundation answers on fixed formats and a synthetic stream."""

from hashlib import sha256
import re


SOURCE = "7488de6af345206038bc7063f6df26ded954e93a3f7613d0656cf44418c7b2dc"
_C = "8f0786e9e7d520ceba1b8ab203b497d81e66d1ea3b8f21fa7d2bab274d353528"

_LAYOUTS = (
    ("NV12", "1 3 64 65 1920", 3267),
    ("YV12", "1 3 64 65 1920", 3267),
    ("I420", "1 3 64 65 1920", 3267),
    ("YUY2", "4 8 128 132 3840", 4356),
    ("UYVY", "4 8 128 132 3840", 4356),
    ("RGB32", "-4 -12 -256 -260 -7680", 8580),
    ("ARGB32", "-4 -12 -256 -260 -7680", 8580),
    ("RGB24", "-4 -12 -192 -196 -5760", 6468),
    ("RGB565", "-4 -8 -128 -132 -3840", 4356),
    ("L8", "-4 -4 -64 -68 -1920", 2145),
)

# type() prints the major-type predicate, subtype, size, rate, aspect and
# interlace. The two H264 rows mark the default stride as absent ("- 0").
_TYPE = (
    ("IMFMediaType_GetMajorType", 156), ("IMFMediaType_GetGUID", 157),
    ("IMFMediaType_GetUINT64", 158), ("IMFMediaType_GetUINT64", 159),
    ("IMFMediaType_GetUINT32", 161), ("IMFMediaType_GetUINT64", 162),
)
_H264 = "video 1 subtype H264 (0x34363248) 64x48 rate 24/1 stride - 0 aspect 1:1 interlace 7"
_REPLIES = (
    (12, "frame rate of: 0=0:0/0 1=0:10000000/1 166833=0:60000/1001 166667=0:60/1 333667=0:30000/1001"
         " 333333=0:30/1 400000=0:25/1 416666=0:24/1 416667=0:24/1 417083=0:10000000/417083"
         " 200000=0:50/1 1000000=0:10/1 10000000=0:1/1 12345=0:2000000/2469 83333=0:10000000/83333",
     ("MFAverageTimePerFrameToFrameRate", 50)),
    (13, "time per frame of: 30000/1001=0:333667 24000/1001=0:417188 60000/1001=0:166833 24/1=0:416667"
         " 25/1=0:400000 30/1=0:333333 60/1=0:166667 7/3=0:4285714 1/0=0:0 0/1=0:0",
     ("MFFrameRateToAverageTimePerFrame", 58)),
    (15, "JUNK decoders: 0, 0, list 0", ("MFTEnumEx", 73)),
    # The later state predicate requires the non-null branch on line 121.
    (16, "async result: 0, status 0", ("MFCreateAsyncResult", 120), ("IMFAsyncResult_GetStatus", 121)),
    (18, "  state object: 1", ("IMFAsyncResult_GetStateNoAddRef", 125)),
    (19, "  invoke: 0, called 1, on another thread 1, status 0x80004005, state 1",
     ("MFInvokeCallback", 127), ("IMFAsyncResult_GetStatus", 103), ("IMFAsyncResult_GetState", 105)),
    (20, "  work item: 0, called 1, on another thread 1, status 0, state 1",
     ("MFPutWorkItem", 132), ("IMFAsyncResult_GetStatus", 103)),
    (22, "file: 0", ("MFCreateFile", 247)),
    (23, "  length 1, readable 1 seekable 1, read 8: 'ftyp', at 8",
     ("IMFByteStream_GetLength", 253), ("IMFByteStream_GetCapabilities", 254),
     ("IMFByteStream_Read", 255), ("IMFByteStream_GetCurrentPosition", 256)),
    # The successful resolver overwrites hr. Its factory's result is not printed.
    (24, "resolver: 0, media source 1", ("IMFSourceResolver_CreateObjectFromByteStream", 263)),
    (25, "  descriptor: 0, 1 streams, 750 ms", ("IMFMediaSource_CreatePresentationDescriptor", 269),
     ("IMFPresentationDescriptor_GetStreamDescriptorCount", 273), ("IMFPresentationDescriptor_GetUINT64", 274)),
    (26, "  stream 0: selected 1, video 1, types 1", ("IMFPresentationDescriptor_GetStreamDescriptorByIndex", 280),
     ("IMFMediaTypeHandler_GetMajorType", 286), ("IMFMediaTypeHandler_GetMediaTypeCount", 287)),
    (27, "  handler's: " + _H264, *_TYPE),
    (28, "reader on the source: 0", ("MFCreateSourceReaderFromMediaSource", 300)),
    (29, "  native: 0", ("IMFSourceReader_GetNativeMediaType", 225)),
    (30, "  native: " + _H264, *_TYPE),
    (31, "  set NV12: 0", ("IMFSourceReader_SetCurrentMediaType", 234)),
    (32, "  current: video 1 subtype NV12 (0x3231564e) 64x48 rate 24/1 stride 64 aspect 1:1 interlace 7",
     *_TYPE, ("IMFMediaType_GetUINT32", 160)),
    (35, "  seek to 400 ms: 0", ("IMFSourceReader_SetCurrentPosition", 309)),
    (38, "reader from the URL: 0", ("MFCreateSourceReaderFromURL", 328)),
    (39, "  set RGB32: 0", ("IMFSourceReader_SetCurrentMediaType", 336)),
    (40, "  current: video 1 subtype  (0x16) 64x48 rate 24/1 stride 256 aspect 1:1 interlace 2",
     *_TYPE, ("IMFMediaType_GetUINT32", 160)),
    (41, "  duration 0 vt 21 750 ms", ("IMFSourceReader_GetPresentationAttribute", 347)),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _C:
        raise ValueError("unreviewed mfvideo source")
    if [ln for ln, _ in output] != list(range(1, 44)):
        raise ValueError("incomplete or reordered mfvideo transcript")
    lines = source.splitlines()
    rows = []

    def check(number, expected, *sites):
        ln, text = output[number - 1]
        if text != expected:
            raise ValueError(f"unexpected mfvideo reply at {ln}")
        for api, site in sites:
            if not re.search(r"\b" + api + r"\(", lines[site - 1]):
                raise ValueError(f"missing {api} at mfvideo.c:{site}")
            rows.append((api, site, ln, text))

    for ln, (fmt, strides, size) in enumerate(_LAYOUTS, 1):
        check(ln, f"stride {fmt}: {strides}; size 65x33 0 {size}",
              ("MFGetStrideForBitmapInfoHeader", 36), ("MFCalculateImageSize", 43))
    for reply in _REPLIES:
        check(*reply)
    return rows
