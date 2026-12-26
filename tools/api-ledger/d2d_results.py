"""Direct2D matrices, DPI, bitmap creation and draw state on Windows x86."""

from hashlib import sha256


SOURCE = "5cb17572bd4de2c985838281ee237f4d739a83cd95e82ce2899e807813dfa233"
_TEXT = "d06a3d11751a3537d7342c9168fd90c546a787fb5ddff75d870c2c8c4ff524b4"
_RECORD = "b29192a80c0008187718edd2581bcf5282c7475ff6cc5103fcc1dfe8e8d18d42"

# Results from the D2D probe. Image markers do not certify individual calls.
_SITES = (
    (1, 75, "D2D1MakeRotateMatrix"),
    (2, 76, "D2D1MakeRotateMatrix"),
    (3, 77, "D2D1MakeSkewMatrix"),
    (4, 79, "D2D1IsMatrixInvertible"),
    (5, 80, "D2D1InvertMatrix"),
    (6, 93, "ID2D1RenderTarget_GetDpi"),
    (7, 97, "ID2D1Factory_CreateDxgiSurfaceRenderTarget"),
    (7, 99, "ID2D1RenderTarget_GetDpi"),
    (8, 101, "ID2D1RenderTarget_SetDpi"),
    (8, 102, "ID2D1RenderTarget_GetDpi"),
    (13, 169, "ID2D1DeviceContext_CreateBitmapFromDxgiSurface"),
    (14, 172, "ID2D1DeviceContext_CreateBitmapFromDxgiSurface"),
    (18, 219, "D2D1CreateFactory"),
    (19, 224, "ID2D1Factory1_CreateDevice"),
    (20, 226, "ID2D1Device_CreateDeviceContext"),
    (21, 235, "ID2D1RenderTarget_GetDpi"),
    (22, 238, "ID2D1DeviceContext_CreateBitmapFromDxgiSurface"),
    (23, 241, "ID2D1DeviceContext_CreateBitmapFromDxgiSurface"),
    (27, 310, "ID2D1RenderTarget_CreateGradientStopCollection"),
    (29, 339, "ID2D1RenderTarget_CreateBitmap"),
    (31, 358, "ID2D1RenderTarget_EndDraw"),
    (32, 359, "ID2D1RenderTarget_Flush"),
    (33, 362, "ID2D1RenderTarget_EndDraw"),
    (34, 365, "ID2D1RenderTarget_Flush"),
    (35, 366, "ID2D1RenderTarget_EndDraw"),
    (36, 369, "ID2D1RenderTarget_EndDraw"),
    (37, 371, "ID2D1RenderTarget_EndDraw"),
    (38, 374, "ID2D1RenderTarget_EndDraw"),
    (39, 378, "ID2D1RenderTarget_EndDraw"),
)

# The two guarded vtable calls may print a previous HRESULT if skipped.
# Only a non-null context can enter the subsequent GetDpi block.
_DIRECT = {
    224: "f1)[17])(f1, xd, &d2dev)",
    226: "d2dev)[4])(d2dev, D2D1_DEVICE_CONTEXT_OPTIONS_NONE, &holder.dc)",
    310: "rt->lpVtbl->CreateGradientStopCollection(",
}


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed d2d source")
    if [n for n, _ in output] != list(range(1, 41)):
        raise ValueError("incomplete d2d recording")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _RECORD:
        raise ValueError("changed d2d observations")
    lines = source.splitlines()
    if output[20][1] != "dc: dpi 96 96" or "if (dc && ds && ts)" not in lines[232]:
        raise ValueError("missing device context observation")
    rows = []
    for ln, site, name in _SITES:
        text = output[ln - 1][1]
        if _DIRECT.get(site, name + "(") not in lines[site - 1]:
            raise ValueError(f"unexpected d2d call at {site}")
        rows.append((name, site, ln, text))
    return rows
