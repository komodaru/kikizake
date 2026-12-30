"""Positive evidence comes exclusively from the pinned Windows artifacts."""

import hashlib
import re
from collections import Counter

from d3d10_rules import RULES as D3D10_RULES, readbacks as d3d10_readbacks
import d3d10state_results
import d3d9set_results
from d3d11_rules import RULES as D3D11_RULES
from d3d11_partial_rules import RULES as D3D11_PARTIAL_RULES
from d3d12_rules import RULES as D3D12_RULES
from d3d12_more_rules import RULES as D3D12_MORE_RULES
from d3d9_more_rules import RULES as D3D9_MORE_RULES
from d3dx9_rules import RULES as D3DX9_RULES
from dcomp_rules import RULES as DCOMP_RULES
from xaudio2_rules import RULES as XAUDIO2_RULES
from dxgi_rules import RULES as DXGI_RULES
from probe_rules import MARKER_PROBES, RULES as PROBE_RULES
import ole_results
import opengl_results
import opengl_queries
import opengl_buffers
import opengl_state
import d3d10refl_results
import dwrite_results
import gdipfont_results
import mfdxgi_results
import mfengine_results
import mfreader_results
import mfwmv_results
import security_results
import icubrk_results
import windowlife_results
import dce_results
import files_results
import fmt_results
import keymap_results
import emptyname_results
import msgwidth_results
import d2d_results
import cfgmgr_results
import menubar_results
import shell_results
import pipes_results
import mmio_results
import sizes_results
import time_results
import d3d7state_results
import d3d9sb_results
import mfsession_results
import mfvideo_results
import user_results
import versions_results
import smallapis_results
import dinput_results
import gdip_results
import collate_results
import casemap_results
import nls_results
import tci_results
import wicconv_results
import wicmeta_results
import ini_results
import reg_results
import gdipbrush_images
import gdipbrush_results
import dshow_results
import outptr_results
import heap_results
import res_results
import msgwait_results
import sync_results
import gdi_images
import gl_results

X86_PROBES = {
    "gdipfont": (gdipfont_results.SOURCE, gdipfont_results.bind),
    "dwfont": (dwrite_results.FONT_SOURCE, dwrite_results.font),
    "dwritelayout": (dwrite_results.LAYOUT_SOURCE, dwrite_results.layout),
    "d3d10refl": (d3d10refl_results.SOURCE, d3d10refl_results.bind),
    "mfdxgi": (mfdxgi_results.SOURCE, mfdxgi_results.bind),
    "mfengine": (mfengine_results.SOURCE, mfengine_results.bind),
    "mfreader": (mfreader_results.SOURCE, mfreader_results.bind),
    "mfwmv": (mfwmv_results.SOURCE, mfwmv_results.bind),
    "security": (security_results.SOURCE, security_results.bind),
    "icubrk": (icubrk_results.SOURCE, icubrk_results.bind),
    "windowlife": (windowlife_results.SOURCE, windowlife_results.bind),
    "dce": (dce_results.SOURCE, dce_results.bind),
    "files": (files_results.SOURCE, files_results.bind),
    "fmt": (fmt_results.SOURCE, fmt_results.bind),
    "cfgmgr": (cfgmgr_results.SOURCE, cfgmgr_results.bind),
    "d2d": (d2d_results.SOURCE, d2d_results.bind),
    "msgwidth": (msgwidth_results.SOURCE, msgwidth_results.bind),
    "emptyname": (emptyname_results.SOURCE, emptyname_results.bind),
    "keymap": (keymap_results.SOURCE, keymap_results.bind),
    "menubar": (menubar_results.SOURCE, menubar_results.bind),
    "shell": (shell_results.SOURCE, shell_results.bind),
    "pipes": (pipes_results.SOURCE, pipes_results.bind),
    "mmio": (mmio_results.SOURCE, mmio_results.bind),
    "sizes": (sizes_results.SOURCE, sizes_results.bind),
    "time": (time_results.SOURCE, time_results.bind),
    "d3d7state": (d3d7state_results.SOURCE, d3d7state_results.bind),
    "d3d9sb": (d3d9sb_results.SOURCE, d3d9sb_results.bind),
    "mfsession": (mfsession_results.SOURCE, mfsession_results.bind),
    "mfvideo": (mfvideo_results.SOURCE, mfvideo_results.bind),
    "user": (user_results.SOURCE, user_results.bind),
    "versions": (versions_results.SOURCE, versions_results.bind),
    "smallapis": (smallapis_results.SOURCE, smallapis_results.bind),
    "dinput": (dinput_results.SOURCE, dinput_results.bind),
    "gdip": (gdip_results.SOURCE, gdip_results.bind),
    "collate": (collate_results.SOURCE, collate_results.bind),
    "casemap": (casemap_results.SOURCE, casemap_results.bind),
    "nls": (nls_results.SOURCE, nls_results.bind),
    "tci": (tci_results.SOURCE, tci_results.bind),
    "wicconv": (wicconv_results.SOURCE, wicconv_results.bind),
    "wicmeta": (wicmeta_results.SOURCE, wicmeta_results.bind),
    "ini": (ini_results.SOURCE, ini_results.bind),
    "reg": (reg_results.SOURCE, reg_results.bind),
    "gdipbrush": (gdipbrush_results.SOURCE, gdipbrush_results.bind),
    "dshow": (dshow_results.SOURCE, dshow_results.bind),
    "outptr": (outptr_results.SOURCE, outptr_results.bind),
    "heap": (heap_results.SOURCE, heap_results.bind),
    "res": (res_results.RECORD_SOURCE, res_results.bind),
    "msgwait": (msgwait_results.SOURCE, msgwait_results.bind),
    "ole": (ole_results.SOURCE, ole_results.bind),
    "sync": (sync_results.SOURCE, sync_results.bind),
    "gdi": (gdi_images.SOURCE, gdi_images.bind),
    "gl": (gl_results.SOURCE, gl_results.bind),
}

# Reviewed bindings between case instructions and distinctive Windows result lines.
# A helper may produce multiple results. No call is inferred just from a suite name.
D2D_STROKE_APIS = "ID2D1Factory_CreateStrokeStyle " + " ".join(
    "ID2D1StrokeStyle_Get" + method
    for method in "StartCap EndCap DashCap LineJoin MiterLimit DashStyle DashOffset Dashes DashesCount".split()
)
D2D_PATH_APIS = (
    "ID2D1Factory_CreatePathGeometry ID2D1PathGeometry_Open "
    "ID2D1SimplifiedGeometrySink_SetFillMode ID2D1SimplifiedGeometrySink_BeginFigure "
    "ID2D1GeometrySink_AddLine ID2D1GeometrySink_AddBezier "
    "ID2D1SimplifiedGeometrySink_EndFigure ID2D1SimplifiedGeometrySink_Close"
)
D2D_TARGET_INFO_APIS = (
    "ID2D1RenderTarget_GetSize ID2D1RenderTarget_GetPixelSize ID2D1RenderTarget_GetPixelFormat "
    "ID2D1RenderTarget_GetDpi ID2D1RenderTarget_GetMaximumBitmapSize ID2D1RenderTarget_GetAntialiasMode "
    "ID2D1RenderTarget_GetTransform ID2D1RenderTarget_GetTags"
)
D2D_BITMAP_INFO_APIS = (
    "ID2D1Bitmap_GetSize ID2D1Bitmap_GetPixelSize ID2D1Bitmap_GetPixelFormat ID2D1Bitmap_GetDpi"
)
D2D_SOLID_BRUSH = "ID2D1RenderTarget_CreateSolidColorBrush"
D2D_RULES = [
    ("d2rot", r"rot", "D2D1MakeRotateMatrix"),
    ("d2skew", r"skew", "D2D1MakeSkewMatrix"),
    ("d2inv", r"inv", "D2D1IsMatrixInvertible D2D1InvertMatrix"),
    ("d2sincos", r"sincos", "D2D1SinCos"),
    ("d2tan", r"tan", "D2D1Tan"),
    ("d2vec3", r"vec3", "D2D1Vec3Length"),
    ("d2cs", r"cs", "D2D1ConvertColorSpace"),
    ("d2stroke", r"stroke =", D2D_STROKE_APIS),
    ("d2rect", r"rect", "D2D1CreateFactory ID2D1Factory_CreateRectangleGeometry"),
    ("d2ell", r"ell", "ID2D1Factory_CreateEllipseGeometry"),
    ("d2rrect", r"rrect", "ID2D1Factory_CreateRoundedRectangleGeometry"),
    ("d2xf", r"xf", "ID2D1Factory_CreateTransformedGeometry"),
    ("d2path", r"path(?= 00000000 00000000)", D2D_PATH_APIS),
    ("d2sink", r"sink.* open", "ID2D1Factory_CreatePathGeometry ID2D1PathGeometry_Open"),
    ("d2sink", r"sink.* close", "ID2D1SimplifiedGeometrySink_Close"),
    ("d2sink", r"sink.* count", "ID2D1PathGeometry_GetFigureCount ID2D1PathGeometry_GetSegmentCount"),
    ("d2bounds", r"bounds", "ID2D1Geometry_GetBounds"),
    ("d2in", r"in", "ID2D1Geometry_FillContainsPoint"),
    ("d2area", r"area", "ID2D1Geometry_ComputeArea"),
    ("d2len", r"len", "ID2D1Geometry_ComputeLength"),
    ("d2cmp", r"cmp", "ID2D1Geometry_CompareWithGeometry"),
    ("d2count", r"count", "ID2D1PathGeometry_GetFigureCount ID2D1PathGeometry_GetSegmentCount"),
    ("d2simp", r"simp.*hr", "ID2D1Geometry_Simplify"),
    ("d2outline", r"outline.*hr", "ID2D1Geometry_Outline"),
    ("d2widen", r"widen.*hr", "ID2D1Geometry_Widen"),
    ("d2widenstyle", r"widenstyle.*hr", "ID2D1Geometry_Widen ID2D1Factory_CreateStrokeStyle"),
    ("d2combine", r"combine.*hr", "ID2D1Geometry_CombineWithGeometry"),
    ("d2tess", r"tess.*hr", "ID2D1Geometry_Tessellate"),
    ("d2target", r"target", "ID2D1Factory_CreateWicBitmapRenderTarget ID2D1RenderTarget_BeginDraw"),
    ("d2aa", r"info size", "ID2D1RenderTarget_SetAntialiasMode"),
    ("d2xform", r"info size", "ID2D1RenderTarget_SetTransform"),
    ("d2clear", r"px", "ID2D1RenderTarget_Clear"),
    ("d2fill", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_FillRectangle"),
    ("d2fillg", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_FillGeometry"),
    ("d2fillell", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_FillEllipse"),
    ("d2fillrrect", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_FillRoundedRectangle"),
    ("d2fillo", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_FillRectangle"),
    (
        "d2fillmesh",
        r"mesh",
        "ID2D1RenderTarget_CreateMesh ID2D1Mesh_Open ID2D1TessellationSink_AddTriangles "
        "ID2D1TessellationSink_Close " + D2D_SOLID_BRUSH,
    ),
    ("d2fillmesh", r"px", "ID2D1RenderTarget_FillMesh"),
    ("d2brush", r"brush", D2D_SOLID_BRUSH + " ID2D1SolidColorBrush_GetColor ID2D1Brush_GetOpacity"),
    ("d2read", r"end", "ID2D1RenderTarget_EndDraw"),
    ("d2info", r"info size", D2D_TARGET_INFO_APIS),
    ("d2dpi", r"info size", "ID2D1RenderTarget_SetDpi"),
    ("d2tags", r"flush", "ID2D1RenderTarget_SetTags"),
    ("d2flush", r"flush", "ID2D1RenderTarget_Flush"),
    ("d2textaa", r"textaa", "ID2D1RenderTarget_SetTextAntialiasMode ID2D1RenderTarget_GetTextAntialiasMode"),
    ("d2clip", r"px", "ID2D1RenderTarget_PushAxisAlignedClip"),
    ("d2unclip", r"px", "ID2D1RenderTarget_PopAxisAlignedClip"),
    ("d2layer", r"px", "ID2D1RenderTarget_CreateLayer ID2D1RenderTarget_PushLayer"),
    ("d2poplayer", r"px", "ID2D1RenderTarget_PopLayer"),
    (
        "d2state",
        r"info size",
        "ID2D1Factory_CreateDrawingStateBlock ID2D1RenderTarget_SaveDrawingState ID2D1RenderTarget_RestoreDrawingState",
    ),
    (
        "d2grad",
        r"px",
        "ID2D1RenderTarget_CreateGradientStopCollection ID2D1RenderTarget_CreateLinearGradientBrush "
        "ID2D1RenderTarget_CreateRadialGradientBrush ID2D1RenderTarget_FillRectangle",
    ),
    (
        "d2gradg",
        r"px",
        "ID2D1RenderTarget_CreateGradientStopCollection ID2D1RenderTarget_CreateLinearGradientBrush "
        "ID2D1RenderTarget_CreateRadialGradientBrush ID2D1RenderTarget_FillGeometry",
    ),
    ("d2bmp", r"bmp", "ID2D1RenderTarget_CreateBitmap"),
    ("d2bmpwic", r"bmp", "ID2D1RenderTarget_CreateBitmapFromWicBitmap"),
    ("d2bmpinfo", r"bmpinfo size", D2D_BITMAP_INFO_APIS),
    ("d2compatible", r"compatible", "ID2D1RenderTarget_CreateCompatibleRenderTarget"),
    ("d2compatible", r"info size", D2D_TARGET_INFO_APIS),
    ("d2compatible", r"compatbmp", "ID2D1BitmapRenderTarget_GetBitmap ID2D1Bitmap_GetDpi"),
    ("d2compatbegin", r"compatible", "ID2D1RenderTarget_CreateCompatibleRenderTarget ID2D1RenderTarget_BeginDraw"),
    ("d2compatend", r"compatend", "ID2D1RenderTarget_EndDraw"),
    ("d2compatend", r"compatexport", "ID2D1BitmapRenderTarget_GetBitmap"),
    ("d2bmpcopy", r"bmpcopy", "ID2D1Bitmap_CopyFromBitmap"),
    ("d2bmprt", r"bmprt", "ID2D1Bitmap_CopyFromRenderTarget"),
    ("d2bmpmem", r"bmpmem", "ID2D1Bitmap_CopyFromMemory"),
    ("d2drawbmp", r"px", "ID2D1RenderTarget_DrawBitmap"),
    ("d2opacitymask", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_FillOpacityMask"),
    ("d2bbrush", r"px", "ID2D1RenderTarget_CreateBitmapBrush ID2D1RenderTarget_FillRectangle"),
    ("d2line", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_DrawLine"),
    ("d2drawrect", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_DrawRectangle"),
    ("d2drawg", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_DrawGeometry"),
    ("d2drawgstyle", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_DrawGeometry ID2D1Factory_CreateStrokeStyle"),
    ("d2drawell", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_DrawEllipse"),
    ("d2drawrrect", r"px", D2D_SOLID_BRUSH + " ID2D1RenderTarget_DrawRoundedRectangle"),
]
D2D_SUITES = (
    "d2d d2dgradientmap d2dhugecurve d2dlimits d2dmatrix d2doutlinehollow d2droundturn "
    "d2dwidendash d2dwidendashcurve d2dwidenstyle d2dwidenworld"
).split()
DDRAW_HRESULT = r"[0-9a-f]{8}"
DDRAW_SURFACE_DUMP = r"dd \d+ \d+ \d+ \d+"
DDRAW_BASE_RULES = [
    ("dd", r"dd ok", "DirectDrawCreateEx IDirectDraw7_SetCooperativeLevel", True),
    ("ddsurf", rf"ddsurf failed {DDRAW_HRESULT}", "IDirectDraw7_CreateSurface", True),
    ("ddsurf", DDRAW_SURFACE_DUMP, "IDirectDraw7_CreateSurface", True),
    ("dddump", DDRAW_SURFACE_DUMP, "IDirectDrawSurface7_Lock IDirectDrawSurface7_Unlock", True),
    ("ddblt", rf"ret {DDRAW_HRESULT}", "IDirectDrawSurface7_Blt", True),
    ("ddcolor", rf"ret {DDRAW_HRESULT}", "IDirectDrawSurface7_Blt", True),
    ("ddfast", rf"ret {DDRAW_HRESULT}", "IDirectDrawSurface7_BltFast", True),
    ("ddkey", rf"ddkey hr {DDRAW_HRESULT}", "IDirectDrawSurface7_SetColorKey", True),
]
DDRAW_CLIP_RULES = [
    (
        "ddclip 0 2 1 9 6 4 5 14 11",
        r"cliplist",
        "IDirectDraw7_CreateClipper IDirectDrawClipper_SetClipList IDirectDrawSurface7_SetClipper",
    ),
    ("ddcliplist", r"cliplist", "IDirectDrawSurface7_GetClipper IDirectDrawClipper_GetClipList"),
    ("ddcliplist", rf"cliplist clipper hr {DDRAW_HRESULT}", "IDirectDrawSurface7_GetClipper", True),
    ("ddcliplist", rf"cliplist hr {DDRAW_HRESULT}", "IDirectDrawClipper_GetClipList", True),
]
DDRAW_PALETTE_RULES = [
    ("ddpal", rf"ddpal hr {DDRAW_HRESULT}", "IDirectDraw7_CreatePalette", True),
    ("ddpal", rf"palcaps {DDRAW_HRESULT}", "IDirectDraw7_CreatePalette", True),
    ("ddpalcaps", rf"palcaps {DDRAW_HRESULT}", "IDirectDrawPalette_GetCaps", True),
    ("ddpalget", r"pal [0-9a-f]+", "IDirectDrawPalette_GetEntries", True),
    ("ddpalget", rf"palget hr {DDRAW_HRESULT}", "IDirectDrawPalette_GetEntries", True),
    ("ddpalset", rf"palset hr {DDRAW_HRESULT}", "IDirectDrawPalette_SetEntries", True),
    ("ddsetpal", rf"setpal hr {DDRAW_HRESULT}", "IDirectDrawSurface7_SetPalette", True),
    ("ddgetpal", r"getpal \d+", "IDirectDrawSurface7_GetPalette", True),
    ("ddgetpal", rf"getpal hr {DDRAW_HRESULT}", "IDirectDrawSurface7_GetPalette", True),
]
DDRAW_DC_RULES = [
    ("ddgetdc", rf"getdc hr {DDRAW_HRESULT}", "IDirectDrawSurface7_GetDC", True),
    ("ddgetdc", r"dcbpp \d+ -?\d+ -?\d+ -?\d+", "IDirectDrawSurface7_GetDC", True),
    ("ddgetdc", r"pixel [0-9a-f]{6}", "IDirectDrawSurface7_GetDC", True),
    ("ddreldc", rf"reldc hr {DDRAW_HRESULT}", "IDirectDrawSurface7_ReleaseDC", True),
]
DDRAW_LOCK_RULES = [
    ("ddlock", r"lock -?\d+ -?\d+", "IDirectDrawSurface7_Lock", True),
    ("ddlock", rf"lock hr {DDRAW_HRESULT}", "IDirectDrawSurface7_Lock", True),
    ("ddunlock", rf"unlock {DDRAW_HRESULT}", "IDirectDrawSurface7_Unlock", True),
    (
        "dddesc",
        r"desc [0-9a-f]{8} \d+ \d+ -?\d+ [0-9a-f]{8} [0-9a-f]{8} \d+ "
        r"[0-9a-f]{8} [0-9a-f]{8} [0-9a-f]{8} [0-9a-f]{8}",
        "IDirectDrawSurface7_GetSurfaceDesc",
        True,
    ),
]
DDRAW_FLIP_RULES = [
    ("ddcoop", rf"coop {DDRAW_HRESULT}", "IDirectDraw7_SetCooperativeLevel", True),
    ("ddchain", rf"chain hr {DDRAW_HRESULT}", "IDirectDraw7_CreateSurface", True),
    ("ddchain", r"chain [1-8]", "IDirectDraw7_CreateSurface", True),
    ("ddchain 0 1", r"chain [1-8]", "IDirectDrawSurface7_GetAttachedSurface", True),
    ("ddflip", rf"flip {DDRAW_HRESULT}", "IDirectDrawSurface7_Flip", True),
]
D3D7_BOOT_RESULT = r"d3d (?:ok|qi [0-9a-f]{8})"
D3D7_DEV_RESULT = r"d3ddev(?: ok| (?:surface |z |attach |viewport )?hr [0-9a-f]{8})"
D3D7_RT_DUMP = r"dd rt \d+ \d+ \d+"
D3D7_Z_DUMP = r"dd z \d+ \d+ \d+"
D3D7_RULES = [
    ("d3d 1", D3D7_BOOT_RESULT, "DirectDrawCreate IDirectDraw_SetCooperativeLevel", True),
    ("d3d 2", D3D7_BOOT_RESULT, "DirectDrawCreate IDirectDraw_SetCooperativeLevel", True),
    ("d3d 3", D3D7_BOOT_RESULT, "DirectDrawCreate IDirectDraw_SetCooperativeLevel", True),
    ("d3d 1", D3D7_DEV_RESULT, "IDirectDraw_CreateSurface", True),
    ("d3d 2", D3D7_DEV_RESULT, "IDirectDraw_CreateSurface", True),
    ("d3d 3", D3D7_DEV_RESULT, "IDirectDraw4_CreateSurface", True),
    ("d3d 7", D3D7_DEV_RESULT, "IDirectDraw7_CreateSurface", True),
    ("d3d 1", D3D7_RT_DUMP, "IDirectDrawSurface_Lock IDirectDrawSurface_Unlock", True),
    ("d3d 2", D3D7_RT_DUMP, "IDirectDrawSurface_Lock IDirectDrawSurface_Unlock", True),
    ("d3d 3", D3D7_RT_DUMP, "IDirectDrawSurface4_Lock IDirectDrawSurface4_Unlock", True),
    ("d3d 7", D3D7_RT_DUMP, "IDirectDrawSurface7_Lock IDirectDrawSurface7_Unlock", True),
    (
        "d3d 3",
        D3D7_Z_DUMP,
        "IDirectDrawSurface4_AddAttachedSurface IDirectDrawSurface4_Lock IDirectDrawSurface4_Unlock",
        True,
    ),
    (
        "d3d 7",
        D3D7_Z_DUMP,
        "IDirectDrawSurface7_AddAttachedSurface IDirectDrawSurface7_Lock IDirectDrawSurface7_Unlock",
        True,
    ),
]
D3D7_DEV_RULES = [
    (
        "d3d 2",
        D3D7_Z_DUMP,
        "IDirectDrawSurface_AddAttachedSurface IDirectDrawSurface_Lock IDirectDrawSurface_Unlock",
        True,
    ),
]
RULES = {
    **{suite: D2D_RULES for suite in D2D_SUITES},
    "gdiplus": [
        ("gpbitmap", r"bitmap [0-9]+", "GdipCreateBitmapFromScan0", True),
        ("gpread", r"read [0-9]+", "GdipBitmapLockBits", True),
        ("gpwrite", r"write 0 [0-9]+", "GdipBitmapLockBits GdipBitmapUnlockBits", True),
        ("gpset", r"set [0-9]+", "GdipBitmapSetPixel", True),
        ("gpget", r"get (?:0 [0-9a-f]{8}|[1-9][0-9]*)", "GdipBitmapGetPixel", True),
        ("gpinfo", r"info [0-9a-f]{8} [0-9]+ [0-9]+ palette 0 [0-9]+ [0-9]+",
         "GdipGetImagePixelFormat GdipGetImageWidth GdipGetImageHeight GdipGetImagePaletteSize GdipGetImagePalette", True),
        ("gpclear", r"clear 0 [0-9]+", "GdipGetImageGraphicsContext GdipGraphicsClear", True),
        # All three statuses must have succeeded for the fill to report zero.
        ("gpfill", r"fill 0 0", "GdipGetImageGraphicsContext GdipSetCompositingQuality GdipCreateSolidFill GdipFillRectangleI", True),
        ("gprotate", r"rotate [0-9]+ [0-9]+ [0-9]+", "GdipImageRotateFlip GdipGetImageWidth GdipGetImageHeight", True),
        ("gpclone", r"clone [0-9]+", "GdipCloneBitmapAreaI", True),
    ],
    # The gradient and texture commands use slot 0. The texture case also
    # creates two other brushes on slot 1 with the same "brush" output label.
    "gdiplusline": [
        ("gppen", r"pen [0-9]+(?: [0-9]+)*", "GdipCreatePen1", True),
        *((f"gppen {op}", "pen", "GdipSetPen" + suffix) for op, suffix in (
            ("dash", "DashStyle"), ("cap", "LineCap197819"), ("join", "LineJoin"),
            ("align", "Mode"), ("miter", "MiterLimit"), ("compound", "CompoundArray"),
            ("dashoff", "DashOffset"), ("dasharray", "DashArray"),
            ("start", "CustomStartCap"), ("end", "CustomEndCap"),
        )),
        ("gppen arrowcap", "pen", "GdipCreateAdjustableArrowCap GdipSetAdjustableArrowCapMiddleInset"),
        ("gppen customcap", "pen", "GdipCreateCustomLineCap GdipSetCustomLineCapWidthScale "
         "GdipSetCustomLineCapStrokeJoin GdipSetCustomLineCapStrokeCaps"),
        ("gpshape matrix", "shape 0 0", "GdipSetWorldTransform", True),
        *((f"gpshape pen {shape}", "shape 0 0", "GdipDraw" + method, True) for shape, method in (
            ("line", "Line"), ("rect", "Rectangle"), ("ellipse", "Ellipse"), ("bezier", "Bezier"),
            ("arc", "Arc"), ("pie", "Pie"), ("lines", "Lines"), ("polygon", "Polygon"),
            ("curve", "Curve2"), ("closedcurve", "ClosedCurve2"),
        )),
        *((f"gpshape brush {shape}", "shape 0 0", "GdipFill" + method, True) for shape, method in (
            ("ellipse", "Ellipse"), ("pie", "Pie"), ("polygon", "Polygon"), ("closedcurve", "ClosedCurve2"),
        )),
    ],
    "gdipluspaint": [
        ("gpbrush 0 hatch", r"brush [0-9]+", "GdipCreateHatchBrush", True),
    ],
    "gdipluspath": [
        ("gpfillpath", "fillpath 0 0", "GdipFillPath", True),
        ("gppathinfo", "pathpts 0 0", "GdipGetPathTypes GdipGetPathPoints", True),
        ("gppath", r"path [0-9]+", "GdipCreatePath", True),
        ("gpflat", r"flat [0-9]+", "GdipFlattenPath", True),
        ("gpwiden", r"widen [0-9]+", "GdipWidenPath", True),
        ("gppathinfo", r"pathinfo [0-9]+ [0-9]+", "GdipGetPointCount", True),
        ("gppathinfo", r"bounds [0-9]+(?: [0-9a-f]{8}){4}", "GdipGetPathWorldBounds", True),
        *((f"gpadd 0 {op}", r"add [0-9]+", "Gdip" + method, True) for op, method in (
            ("line", "AddPathLine"), ("lines", "AddPathLine2"), ("rect", "AddPathRectangle"),
            ("ellipse", "AddPathEllipse"), ("arc", "AddPathArc"), ("pie", "AddPathPie"),
            ("bezier", "AddPathBezier"), ("beziers", "AddPathBeziers"), ("polygon", "AddPathPolygon"),
            ("curve", "AddPathCurve2"), ("closedcurve", "AddPathClosedCurve2"),
            ("close", "ClosePathFigure"), ("start", "StartPathFigure"),
        )),
    ],
    "gdiplusdraw": [
        ("gpattr", r"attr [0-9]+ [0-9]+", "GdipCreateImageAttributes", True),
        ("gpattr 0 matrix", r"attr 0 [0-9]+", "GdipSetImageAttributesColorMatrix", True),
        # Only success proves that every short-circuited call ran. The recorder
        # discards the return values of SetCompositingMode and DeleteGraphics.
        ("gpdraw", r"draw 0 0", "GdipGetImageGraphicsContext GdipSetCompositingQuality "
         "GdipSetInterpolationMode GdipSetPixelOffsetMode GdipDrawImageRectRectI", True),
    ],
    "gdiplusbrush": [
        ("gpbrush 0 linear", r"brush [0-9]+", "GdipCreateLineBrushI", True),
        ("gpbrush 0 texture", r"brush [0-9]+", "GdipCreateTexture", True),
        ("gpbrushinfo 0", r"brushinfo 0 4 0(?: [0-9a-f]{8}){4} 0(?: [0-9a-f]{8}){6}",
         "GdipGetBrushType GdipGetLineRect GdipCreateMatrix2 GdipGetLineTransform GdipGetMatrixElements", True),
        ("gpbrushinfo 0", r"brushinfo 0 2 0(?: [0-9a-f]{8}){6}",
         "GdipGetBrushType GdipCreateMatrix2 GdipGetTextureTransform GdipGetMatrixElements", True),
        ("gppaint", r"paint 0 0", "GdipGetImageGraphicsContext GdipSetCompositingQuality GdipSetSmoothingMode "
         "GdipSetPixelOffsetMode GdipSetRenderingOrigin GdipFillRectangle", True),
    ],
    # gdiplus.c prints both the query status and the inversion status in matinv.
    # Matrix deletion in the reset has no recorded result.
    "gdiplusmat": [
        ("gpmatrix", r"matrix [0-9]+", "GdipCreateMatrix2", True),
        ("gpmatrix", r"elements 0(?: [0-9a-f]{8}){6}", "GdipGetMatrixElements", True),
        ("gpmatmul", r"matmul [0-9]+", "GdipMultiplyMatrix", True),
        ("gpmatinv", r"matinv [0-9]+ [01] [0-9]+", "GdipIsMatrixInvertible GdipInvertMatrix", True),
        ("gpmatpts", r"pts 0(?: [0-9a-f]{8} [0-9a-f]{8}){1,16}", "GdipTransformMatrixPoints", True),
    ],
    "ddraw": DDRAW_BASE_RULES,
    "ddclip": DDRAW_BASE_RULES + DDRAW_CLIP_RULES,
    "ddpal": DDRAW_BASE_RULES + DDRAW_PALETTE_RULES,
    "dddc": DDRAW_BASE_RULES + DDRAW_PALETTE_RULES + DDRAW_DC_RULES + DDRAW_LOCK_RULES,
    "ddlock": DDRAW_BASE_RULES + DDRAW_LOCK_RULES,
    "ddflip": DDRAW_BASE_RULES + DDRAW_LOCK_RULES + DDRAW_FLIP_RULES,
    "dd8": DDRAW_BASE_RULES + DDRAW_CLIP_RULES + DDRAW_PALETTE_RULES + DDRAW_DC_RULES + DDRAW_LOCK_RULES,
    "d3d7": D3D7_RULES,
    "d3d7dev": D3D7_DEV_RULES,
    "ntstr": [
        (op, op, api)
        for op, api in zip(
            "a2i u2i i2a i2u a2u".split(),
            "RtlCharToInteger RtlUnicodeStringToInteger RtlIntegerToChar RtlIntegerToUnicodeString RtlAnsiStringToUnicodeString".split(),
        )
    ],
    "ntcase": [
        ("tab up", "tab up", "RtlUpcaseUnicodeChar"),
        ("tab down", "tab down", "RtlDowncaseUnicodeChar"),
    ],
    "dsound": [
        ("ds", "ds", "DirectSoundCreate"),
        ("ds8", "ds", "DirectSoundCreate8"),
        ("dscoop 2", "coop", "IDirectSound_SetCooperativeLevel"),
        ("dscaps", "caps", "IDirectSound_GetCaps"),
        ("dscompact", "compact", "IDirectSound_Compact"),
        ("dsspeaker", "speaker", "IDirectSound_GetSpeakerConfig"),
        ("dsspeakerset 4", "speakerset", "IDirectSound_SetSpeakerConfig"),
        ("dsinit", "dsinit", "IDirectSound_Initialize"),
        ("dsverify", "verify", "IDirectSound8_VerifyCertification"),
        ("dsdeviceid playback", "deviceid", "Windows.Win32.Media.Audio.DirectSound.GetDeviceID"),
        ("dsbuf 0 1000 pcm16s44 freq pan vol", "dsbuf 0", "IDirectSound_CreateSoundBuffer"),
        ("dsbdup 1 0", "bdup", "IDirectSound_DuplicateSoundBuffer"),
        ("dsbcaps 0", "bcaps", "IDirectSoundBuffer_GetCaps"),
        ("dsbfmt 0", "bfmt", "IDirectSoundBuffer_GetFormat"),
        ("dsbget 0 freq", "bget freq", "IDirectSoundBuffer_GetFrequency"),
        ("dsbget 0 pan", "bget pan", "IDirectSoundBuffer_GetPan"),
        ("dsbget 0 vol", "bget vol", "IDirectSoundBuffer_GetVolume"),
        ("dsbget 0 status", "bget status", "IDirectSoundBuffer_GetStatus"),
        ("dsbget 0 pos", "bget pos", "IDirectSoundBuffer_GetCurrentPosition"),
        ("dsbset 0 freq 44100", "bset freq", "IDirectSoundBuffer_SetFrequency"),
        ("dsbset 0 pan 0", "bset pan", "IDirectSoundBuffer_SetPan"),
        ("dsbset 0 vol 0", "bset vol", "IDirectSoundBuffer_SetVolume"),
        ("dsbset 0 pos 0", "bset pos", "IDirectSoundBuffer_SetCurrentPosition"),
        ("dsbplay 0 0", "bplay", "IDirectSoundBuffer_Play"),
        ("dsbstop 0", "bstop", "IDirectSoundBuffer_Stop"),
        ("dsbrestore 0", "brestore", "IDirectSoundBuffer_Restore"),
        ("dsbinit 0", "binit", "IDirectSoundBuffer_Initialize"),
        ("dsbsetfmt 0 pcm16s44", "bsetfmt", "IDirectSoundBuffer_SetFormat"),
        ("dsblock 0 0 32 0", "block", "IDirectSoundBuffer_Lock"),
        ("dsbunlock 0", "bunlock", "IDirectSoundBuffer_Unlock"),
        ("dsbnotify 0 1 0", "bnotify", "IDirectSoundNotify_SetNotificationPositions"),
        ("dsbfx 0 echo distortion compressor parameq waves", "bfx", "IDirectSoundBuffer8_SetFX"),
        ("dsbacquire 0 0 5", "bacquire", "IDirectSoundBuffer8_AcquireResources"),
        ("dsbfxobj 0 0 echo", "bfxobj", "IDirectSoundBuffer8_GetObjectInPath"),
        ("dsenum", "enum", "DirectSoundEnumerateA"),
        ("dsenumw", "enum", "DirectSoundEnumerateW"),
        ("dscenum", "cenum", "DirectSoundCaptureEnumerateA"),
        ("dscenumw", "cenum", "DirectSoundCaptureEnumerateW"),
        ("ds3lget 0 all", "l3get all", "IDirectSound3DListener_GetAllParameters"),
        ("ds3lget 0 pos", "l3get pos", "IDirectSound3DListener_GetPosition"),
        ("ds3lset 0 pos", "l3set pos", "IDirectSound3DListener_SetPosition"),
        ("ds3lget 0 vel", "l3get vel", "IDirectSound3DListener_GetVelocity"),
        ("ds3lset 0 vel", "l3set vel", "IDirectSound3DListener_SetVelocity"),
        ("ds3lget 0 orient", "l3get orient", "IDirectSound3DListener_GetOrientation"),
        ("ds3lset 0 orient", "l3set orient", "IDirectSound3DListener_SetOrientation"),
        ("ds3lget 0 distance", "l3get distance", "IDirectSound3DListener_GetDistanceFactor"),
        ("ds3lset 0 distance", "l3set distance", "IDirectSound3DListener_SetDistanceFactor"),
        ("ds3lget 0 doppler", "l3get doppler", "IDirectSound3DListener_GetDopplerFactor"),
        ("ds3lset 0 doppler", "l3set doppler", "IDirectSound3DListener_SetDopplerFactor"),
        ("ds3lget 0 rolloff", "l3get rolloff", "IDirectSound3DListener_GetRolloffFactor"),
        ("ds3lset 0 rolloff", "l3set rolloff", "IDirectSound3DListener_SetRolloffFactor"),
        ("ds3lall 0", "l3all", "IDirectSound3DListener_SetAllParameters"),
        ("ds3lcommit 0", "l3commit", "IDirectSound3DListener_CommitDeferredSettings"),
        ("ds3bget 0 all", "b3get all", "IDirectSound3DBuffer_GetAllParameters"),
        ("ds3bget 0 pos", "b3get pos", "IDirectSound3DBuffer_GetPosition"),
        ("ds3bset 0 pos", "b3set pos", "IDirectSound3DBuffer_SetPosition"),
        ("ds3bget 0 vel", "b3get vel", "IDirectSound3DBuffer_GetVelocity"),
        ("ds3bset 0 vel", "b3set vel", "IDirectSound3DBuffer_SetVelocity"),
        ("ds3bget 0 coneorient", "b3get coneorient", "IDirectSound3DBuffer_GetConeOrientation"),
        ("ds3bset 0 coneorient", "b3set coneorient", "IDirectSound3DBuffer_SetConeOrientation"),
        ("ds3bget 0 coneangles", "b3get coneangles", "IDirectSound3DBuffer_GetConeAngles"),
        ("ds3bset 0 coneangles", "b3set coneangles", "IDirectSound3DBuffer_SetConeAngles"),
        ("ds3bget 0 conevol", "b3get conevol", "IDirectSound3DBuffer_GetConeOutsideVolume"),
        ("ds3bset 0 conevol", "b3set conevol", "IDirectSound3DBuffer_SetConeOutsideVolume"),
        ("ds3bget 0 maxdist", "b3get maxdist", "IDirectSound3DBuffer_GetMaxDistance"),
        ("ds3bset 0 maxdist", "b3set maxdist", "IDirectSound3DBuffer_SetMaxDistance"),
        ("ds3bget 0 mindist", "b3get mindist", "IDirectSound3DBuffer_GetMinDistance"),
        ("ds3bset 0 mindist", "b3set mindist", "IDirectSound3DBuffer_SetMinDistance"),
        ("ds3bget 0 mode", "b3get mode", "IDirectSound3DBuffer_GetMode"),
        ("ds3bset 0 mode", "b3set mode", "IDirectSound3DBuffer_SetMode"),
        ("ds3ball 1", "b3all", "IDirectSound3DBuffer_SetAllParameters"),
        ("dsbfxget 0 gargle", "bfxget", "IDirectSoundFXGargle_GetAllParameters"),
        ("dsbfxset 0 gargle", "bfxset", "IDirectSoundFXGargle_SetAllParameters"),
        ("dsbfxget 0 chorus", "bfxget", "IDirectSoundFXChorus_GetAllParameters"),
        ("dsbfxset 0 chorus", "bfxset", "IDirectSoundFXChorus_SetAllParameters"),
        ("dsbfxget 0 flanger", "bfxget", "IDirectSoundFXFlanger_GetAllParameters"),
        ("dsbfxset 0 flanger", "bfxset", "IDirectSoundFXFlanger_SetAllParameters"),
        ("dsbfxget 0 echo", "bfxget", "IDirectSoundFXEcho_GetAllParameters"),
        ("dsbfxset 0 echo", "bfxset", "IDirectSoundFXEcho_SetAllParameters"),
        ("dsbfxget 0 distortion", "bfxget", "IDirectSoundFXDistortion_GetAllParameters"),
        ("dsbfxset 0 distortion", "bfxset", "IDirectSoundFXDistortion_SetAllParameters"),
        ("dsbfxget 0 compressor", "bfxget", "IDirectSoundFXCompressor_GetAllParameters"),
        ("dsbfxset 0 compressor", "bfxset", "IDirectSoundFXCompressor_SetAllParameters"),
        ("dsbfxget 0 parameq", "bfxget", "IDirectSoundFXParamEq_GetAllParameters"),
        ("dsbfxset 0 parameq", "bfxset", "IDirectSoundFXParamEq_SetAllParameters"),
        ("dsbfxget 0 waves", "bfxget", "IDirectSoundFXWavesReverb_GetAllParameters"),
        ("dsbfxset 0 waves", "bfxset", "IDirectSoundFXWavesReverb_SetAllParameters"),
        ("dsbfxget 0 i3dl2", "bfxget obj", "IDirectSoundFXI3DL2Reverb_GetAllParameters"),
        ("dsbfxset 0 i3dl2", "bfxset obj", "IDirectSoundFXI3DL2Reverb_SetAllParameters"),
        ("dsbfxpreset 0 0", "bfxpreset obj", "IDirectSoundFXI3DL2Reverb_SetPreset"),
        ("dsbfxgetpreset 0", "bfxgetpreset obj", "IDirectSoundFXI3DL2Reverb_GetPreset"),
        ("dsbfxquality 0 0", "bfxquality obj", "IDirectSoundFXI3DL2Reverb_SetQuality"),
        ("dsbfxgetquality 0", "bfxgetquality obj", "IDirectSoundFXI3DL2Reverb_GetQuality"),
        ("dscap", "cap", "DirectSoundCaptureCreate"),
        ("dscap8", "cap", "DirectSoundCaptureCreate8"),
        ("dscapinit", "capinit", "IDirectSoundCapture_Initialize"),
        ("dscapcaps", "capcaps", "IDirectSoundCapture_GetCaps"),
        ("capbuf 1 4096 pcm16s44", "capbuf 1", "IDirectSoundCapture_CreateCaptureBuffer"),
        ("capbcaps 1", "capbcaps", "IDirectSoundCaptureBuffer_GetCaps"),
        ("capbfmt 1", "capbfmt", "IDirectSoundCaptureBuffer_GetFormat"),
        ("capbget 0 status", "capbget status", "IDirectSoundCaptureBuffer_GetStatus"),
        ("capbget 0 pos", "capbget pos", "IDirectSoundCaptureBuffer_GetCurrentPosition"),
        ("capbinit 0", "capbinit", "IDirectSoundCaptureBuffer_Initialize"),
        ("capblock 0 0 16 0", "capblock", "IDirectSoundCaptureBuffer_Lock"),
        ("capbunlock 0", "capbunlock", "IDirectSoundCaptureBuffer_Unlock"),
        ("capbstart 0 0", "capbstart", "IDirectSoundCaptureBuffer_Start"),
        ("capbstop 0", "capbstop", "IDirectSoundCaptureBuffer_Stop"),
        ("capbfxstatus 0 2", "capbfxstatus", "IDirectSoundCaptureBuffer8_GetFXStatus"),
        ("capbfxobj 0 0 aec", "capbfxobj", "IDirectSoundCaptureBuffer8_GetObjectInPath"),
        ("capbfxget 0 aec", "capbfxget obj", "IDirectSoundCaptureFXAec_GetAllParameters"),
        ("capbfxset 0 aec", "capbfxset obj", "IDirectSoundCaptureFXAec_SetAllParameters"),
        ("capbfxreset 0 aec", "capbfxreset obj", "IDirectSoundCaptureFXAec_Reset"),
        ("capbfxaecstatus 0", "capbfxaecstatus obj", "IDirectSoundCaptureFXAec_GetStatus"),
        ("capbfxget 0 ns", "capbfxget obj", "IDirectSoundCaptureFXNoiseSuppress_GetAllParameters"),
        ("capbfxset 0 ns", "capbfxset obj", "IDirectSoundCaptureFXNoiseSuppress_SetAllParameters"),
        ("capbfxreset 0 ns", "capbfxreset obj", "IDirectSoundCaptureFXNoiseSuppress_Reset"),
        ("dsfd", "fd", "DirectSoundFullDuplexCreate"),
        ("dsfd", "fdinit", "IDirectSoundFullDuplex_Initialize"),
    ],
    "opengl": [
        ("glpf", r"glpf \d+ n", "DescribePixelFormat"),
        ("glchoose", "glchoose", "ChoosePixelFormat"),
        ("glctx", "glctx ok", "GetPixelFormat"),
        ("glerr", "glerr", "glGetError"),
    ],
    "d3d9": [
        ("device", "device ok", "Direct3DCreate9 IDirect3D9_CreateDevice"),
        ("rs get", r"rs -?\d+ =", "IDirect3DDevice9_GetRenderState"),
        ("rs set", r"rs -?\d+ set hr", "IDirect3DDevice9_SetRenderState"),
        ("tss get", r"tss -?\d+ -?\d+ =", "IDirect3DDevice9_GetTextureStageState"),
        ("tss set", r"tss -?\d+ -?\d+ set hr", "IDirect3DDevice9_SetTextureStageState"),
        ("ss get", r"ss -?\d+ -?\d+ =", "IDirect3DDevice9_GetSamplerState"),
        ("ss set", r"ss -?\d+ -?\d+ set hr", "IDirect3DDevice9_SetSamplerState"),
        ("sb begin", r"sb begin hr", "IDirect3DDevice9_BeginStateBlock"),
        ("sb end", r"sb end hr", "IDirect3DDevice9_EndStateBlock"),
        ("sb create", r"sb create hr", "IDirect3DDevice9_CreateStateBlock"),
        ("sb capture", r"sb capture hr", "IDirect3DStateBlock9_Capture"),
        ("sb apply", r"sb apply hr", "IDirect3DStateBlock9_Apply"),
    ],
    "d3d9draw": [
        ("device", "device ok", "Direct3DCreate9 IDirect3D9_CreateDevice"),
        ("rs get", r"rs -?\d+ =", "IDirect3DDevice9_GetRenderState"),
        ("rs set", r"rs -?\d+ set hr", "IDirect3DDevice9_SetRenderState"),
        ("tss get", r"tss -?\d+ -?\d+ =", "IDirect3DDevice9_GetTextureStageState"),
        ("tss set", r"tss -?\d+ -?\d+ set hr", "IDirect3DDevice9_SetTextureStageState"),
        ("ss get", r"ss -?\d+ -?\d+ =", "IDirect3DDevice9_GetSamplerState"),
        ("ss set", r"ss -?\d+ -?\d+ set hr", "IDirect3DDevice9_SetSamplerState"),
        ("d9target", r"target failed", "IDirect3DDevice9_CreateRenderTarget"),
        ("d9target", r"target depth failed", "IDirect3DDevice9_CreateDepthStencilSurface"),
        ("d9target", r"px rt", "IDirect3DDevice9_SetRenderTarget IDirect3DDevice9_SetDepthStencilSurface"),
        ("d9clear", r"clear hr", "IDirect3DDevice9_Clear"),
        ("d9rt", r"px rt", "IDirect3DSurface9_GetDesc IDirect3DSurface9_LockRect IDirect3DSurface9_UnlockRect"),
        ("d9fvf", r"fvf hr", "IDirect3DDevice9_SetFVF"),
        ("d9getfvf", r"getfvf", "IDirect3DDevice9_GetFVF"),
        ("d9decl", r"decl hr", "IDirect3DDevice9_CreateVertexDeclaration IDirect3DDevice9_SetVertexDeclaration"),
        ("d9getdecl", r"getdecl", "IDirect3DDevice9_GetVertexDeclaration IDirect3DVertexDeclaration9_GetDeclaration"),
        ("d9draw", r"draw hr", "IDirect3DDevice9_BeginScene IDirect3DDevice9_DrawPrimitiveUP IDirect3DDevice9_EndScene"),
        ("d9tex", r"tex failed", "IDirect3DDevice9_CreateTexture"),
        ("d9texfill", r"texfill hr", "IDirect3DTexture9_LockRect IDirect3DTexture9_UnlockRect"),
        ("d9settex", r"settex hr", "IDirect3DDevice9_SetTexture"),
        ("d9viewport", r"viewport hr", "IDirect3DDevice9_SetViewport"),
        ("d9xform", r"xform hr", "IDirect3DDevice9_SetTransform"),
        ("d9scissor", r"scissor hr", "IDirect3DDevice9_SetScissorRect"),
        ("d9check", r"check", "IDirect3D9_CheckDeviceFormat"),
        ("d9palette", r"palette hr", "IDirect3DDevice9_SetPaletteEntries IDirect3DDevice9_SetCurrentTexturePalette"),
    ],
    "d3d9video": [
        ("device", "device ok", "Direct3DCreate9 IDirect3D9_CreateDevice"),
        ("d9vol", r"vol hr", "IDirect3DDevice9_CreateVolumeTexture"),
        ("d9vol", r"vol hr 0+ levels", "IDirect3DBaseTexture9_GetLevelCount"),
        ("d9caps", r"caps", "IDirect3DDevice9_GetDeviceCaps"),
        ("d9yuv", r"yuv hr", "IDirect3DDevice9_CreateOffscreenPlainSurface"),
        ("d9yuv", r"yuv stretch hr", "IDirect3DDevice9_StretchRect"),
        ("d9yuv", r"px rt", "IDirect3DSurface9_LockRect IDirect3DSurface9_UnlockRect"),
    ],
    "dwrite": [
        (
            "dwfont",
            "dwfont analyze hr",
            "DWriteCreateFactory IDWriteFactory5_CreateInMemoryFontFileLoader IDWriteFactory5_RegisterFontFileLoader "
            "IDWriteFactory5_CreateTextAnalyzer IDWriteInMemoryFontFileLoader_CreateInMemoryFontFileReference IDWriteFontFile_Analyze",
        ),
        ("dwfont", "dwfont face hr", "IDWriteFactory5_CreateFontFace"),
        (
            "dwinfo",
            "dwinfo glyphs",
            "IDWriteFontFace_GetGlyphCount IDWriteFontFace_GetType IDWriteFontFace_GetIndex IDWriteFontFace_GetSimulations "
            "IDWriteFontFace_IsSymbolFont IDWriteFontFace1_IsMonospacedFont IDWriteFontFace1_HasVerticalGlyphVariants",
        ),
        ("dwmetrics", "dwmetrics box", "IDWriteFontFace1_GetMetrics"),
        ("dwgdimetrics", "dwgdimetrics upm", "IDWriteFontFace_GetGdiCompatibleMetrics"),
        ("dwcmap", "dwcmap", "IDWriteFontFace_GetGlyphIndices"),
        ("dwglyph", "dwglyph hr", "IDWriteFontFace_GetDesignGlyphMetrics"),
        ("dwgdiglyph", "dwgdiglyph hr", "IDWriteFontFace_GetGdiCompatibleGlyphMetrics"),
        ("dwscript", "run", "IDWriteTextAnalyzer1_AnalyzeScript IDWriteTextAnalyzer1_GetScriptProperties"),
        ("dwbidi", "dwbidi hr", "IDWriteTextAnalyzer1_AnalyzeBidi"),
        ("dwbreak", "dwbreak hr", "IDWriteTextAnalyzer1_AnalyzeLineBreakpoints"),
        ("dwshape", "dwshape glyphs hr", "IDWriteTextAnalyzer1_GetGlyphs"),
        ("dwshape", "place hr", "IDWriteTextAnalyzer1_GetGlyphPlacements"),
        ("dwshape", "gdiplace hr", "IDWriteTextAnalyzer1_GetGdiCompatibleGlyphPlacements"),
        ("dwrun", "dwrun hr", "IDWriteFactory3_CreateGlyphRunAnalysis"),
        ("dwrun", "bounds hr", "IDWriteGlyphRunAnalysis_GetAlphaTextureBounds"),
        ("dwrun", r"bounds hr 00000000 39 37 43 41", "IDWriteGlyphRunAnalysis_CreateAlphaTexture", True),
        (
            "dwlayout",
            "dwlayout families",
            "IDWriteFactory5_CreateFontSetBuilder IDWriteFontSetBuilder1_AddFontFile IDWriteFontSetBuilder1_CreateFontSet "
            "IDWriteFactory5_CreateFontCollectionFromFontSet IDWriteFontCollection1_GetFontFamilyCount "
            "IDWriteFontCollection1_GetFontFamily IDWriteFontFamily_GetFamilyNames IDWriteLocalizedStrings_GetString",
        ),
        (
            "dwlayout",
            "metrics hr",
            "IDWriteFactory5_CreateTextFormat IDWriteTextFormat_SetWordWrapping IDWriteFactory5_CreateTextLayout "
            "IDWriteTextLayout_GetMetrics",
        ),
        ("dwlayout", "line", "IDWriteTextLayout_GetLineMetrics"),
        ("dwlayout", "clusters hr", "IDWriteTextLayout_GetClusterMetrics"),
        (
            "dwlayoutnf",
            "metrics hr",
            "IDWriteFactory5_CreateFontFallbackBuilder IDWriteFontFallbackBuilder_CreateFontFallback IDWriteTextFormat1_SetFontFallback",
        ),
        ("dwfallback", "dwfallback hr", "IDWriteFactory5_GetSystemFontFallback"),
        ("dwfallback", "map", "IDWriteFontFallback_MapCharacters"),
        (
            "dwfallback",
            "font",
            "IDWriteFont_GetFontFamily IDWriteFont_GetWeight IDWriteFont_GetStyle IDWriteFont_GetStretch IDWriteFont_GetSimulations",
        ),
        ("dwfallback", r"font 400 0 5 sim 0 name(?: [0-9]+)+", "IDWriteLocalizedStrings_FindLocaleName", True),
        ("dwfallback", "fmetrics upm", "IDWriteFont_GetMetrics"),
        ("dwfallback", r"glyphs(?: [0-9]+/[0-9]+)*", "IDWriteFont_CreateFontFace", True),
    ],
    "wic": [
        (
            "convert",
            r"conv \d+ \d+ can",
            "IWICImagingFactory_CreatePalette IWICPalette_InitializeCustom "
            "IWICImagingFactory_CreateBitmapFromMemory IWICImagingFactory_CreateFormatConverter "
            "IWICFormatConverter_CanConvert IWICFormatConverter_Initialize IWICFormatConverter_CopyPixels",
        ),
        ("convert idx1", r"conv \d+ \d+ can", "IWICBitmap_SetPalette"),
    ],
    "wicscale": [
        ("wscale", r"wscale(?= 00000000)", "IWICImagingFactory_CreateBitmapScaler IWICBitmapScaler_Initialize"),
        ("winfo", r"winfo(?= 00000000)", "IWICBitmapSource_GetSize IWICBitmapSource_GetPixelFormat IWICBitmapSource_GetResolution"),
    ],
    "wictransform": [
        ("wflip", r"wflip(?= 00000000)", "IWICImagingFactory_CreateBitmapFlipRotator IWICBitmapFlipRotator_Initialize"),
        ("wclip", r"wclip(?= 00000000)", "IWICImagingFactory_CreateBitmapClipper IWICBitmapClipper_Initialize"),
        ("wconv", r"wconv(?= 00000000)", "IWICImagingFactory_CreateFormatConverter IWICFormatConverter_Initialize"),
    ],
    "wiccolor": [
        (
            "wcolor",
            r"wcolor(?= 00000000 00000000 00000000)",
            "IWICImagingFactory_CreateColorContext IWICColorContext_InitializeFromExifColorSpace "
            "IWICImagingFactory_CreateColorTransformer IWICColorTransform_Initialize",
        ),
        (
            "wctx",
            r"wctx(?= 00000000)",
            "IWICImagingFactory_CreateColorContext IWICColorContext_InitializeFromExifColorSpace "
            "IWICColorContext_GetType IWICColorContext_GetExifColorSpace",
        ),
    ],
    "wicdecode": [
        (
            "wdecode",
            r"wdecode(?= 00000000)",
            "IWICImagingFactory_CreateStream IWICStream_InitializeFromMemory "
            "IWICImagingFactory_CreateDecoderFromStream IWICBitmapDecoder_GetContainerFormat IWICBitmapDecoder_GetFrameCount",
        ),
        ("wframe", r"wframe(?= 00000000)", "IWICBitmapDecoder_GetFrame"),
    ],
    "wicencode": [
        (
            "wencode",
            r"wencode(?= 00000000 [a-z0-9]+ ok)",
            "IWICImagingFactory_CreateEncoder IWICBitmapEncoder_Initialize IWICBitmapEncoder_CreateNewFrame "
            "IWICBitmapFrameEncode_Initialize IWICBitmapFrameEncode_SetSize IWICBitmapFrameEncode_SetPixelFormat "
            "IWICBitmapFrameEncode_WriteSource IWICBitmapFrameEncode_Commit IWICBitmapEncoder_Commit",
        ),
        # opt-0-bgra programs EnableV5Header32bppBGRA through the frame's property
        # bag: the encode only reaches the ok step when that Write succeeded.
        (
            "wencode bmp EnableV5Header32bppBGRA=1",
            "wencode 00000000 bgra ok",
            "IPropertyBag2_Write",
            True,
        ),
        (
            "wredecode",
            r"wredecode(?= 00000000)",
            "IWICImagingFactory_CreateStream IWICStream_InitializeFromMemory "
            "IWICImagingFactory_CreateDecoderFromStream IWICBitmapDecoder_GetContainerFormat IWICBitmapDecoder_GetFrameCount",
        ),
    ],
    "wicapi": [
        ("wapifactory", r"wapifactory", "IWICImagingFactory_CreateDecoderFromFilename IWICImagingFactory_CreateDecoderFromStream IWICImagingFactory_CreateDecoderFromFileHandle IWICImagingFactory_CreateComponentInfo IWICImagingFactory_CreateDecoder IWICImagingFactory_CreateEncoder IWICImagingFactory_CreatePalette IWICImagingFactory_CreateFormatConverter IWICImagingFactory_CreateBitmapScaler IWICImagingFactory_CreateBitmapClipper IWICImagingFactory_CreateBitmapFlipRotator IWICImagingFactory_CreateStream IWICImagingFactory_CreateColorContext IWICImagingFactory_CreateColorTransformer IWICImagingFactory_CreateBitmap IWICImagingFactory_CreateBitmapFromSource IWICImagingFactory_CreateBitmapFromSourceRect IWICImagingFactory_CreateBitmapFromMemory IWICImagingFactory_CreateBitmapFromHBITMAP IWICImagingFactory_CreateBitmapFromHICON IWICImagingFactory_CreateComponentEnumerator IWICImagingFactory_CreateFastMetadataEncoderFromDecoder IWICImagingFactory_CreateFastMetadataEncoderFromFrameDecode IWICImagingFactory_CreateQueryWriter IWICImagingFactory_CreateQueryWriterFromReader"),
        ("wapiexports", r"wapiexports", "WICConvertBitmapSource WICCreateBitmapFromSection WICCreateBitmapFromSectionEx WICMapGuidToShortName WICMapShortNameToGuid WICMapSchemaToName"),
        ("wapibitmap", r"wapibitmap", "IWICBitmap_SetPalette IWICBitmap_SetResolution IWICBitmap_Lock IWICBitmapLock_GetSize IWICBitmapLock_GetStride IWICBitmapLock_GetDataPointer IWICBitmapLock_GetPixelFormat IWICBitmapSource_GetSize IWICBitmapSource_GetPixelFormat IWICBitmapSource_GetResolution IWICBitmapSource_CopyPalette IWICBitmapSource_CopyPixels"),
        ("wapipalette", r"wapipalette", "IWICImagingFactory_CreatePalette IWICPalette_InitializePredefined IWICPalette_InitializeCustom IWICPalette_InitializeFromBitmap IWICPalette_InitializeFromPalette IWICPalette_GetType IWICPalette_GetColorCount IWICPalette_GetColors IWICPalette_IsBlackWhite IWICPalette_IsGrayscale IWICPalette_HasAlpha"),
        ("wapistream", r"wapistream", "IWICImagingFactory_CreateStream IWICStream_InitializeFromIStream IWICStream_InitializeFromFilename IWICStream_InitializeFromMemory IWICStream_InitializeFromIStreamRegion"),
        ("wapicolor", r"wapicolor", "IWICImagingFactory_CreateColorContext IWICImagingFactory_CreateColorTransformer IWICColorContext_InitializeFromFilename IWICColorContext_InitializeFromMemory IWICColorContext_InitializeFromExifColorSpace IWICColorContext_GetType IWICColorContext_GetProfileBytes IWICColorContext_GetExifColorSpace IWICColorTransform_Initialize"),
        ("wapicomponent", r"wapicomponent", "IWICComponentInfo_GetComponentType IWICComponentInfo_GetCLSID IWICComponentInfo_GetSigningStatus IWICComponentInfo_GetAuthor IWICComponentInfo_GetVendorGUID IWICComponentInfo_GetVersion IWICComponentInfo_GetSpecVersion IWICComponentInfo_GetFriendlyName IWICBitmapCodecInfo_GetContainerFormat IWICBitmapCodecInfo_GetPixelFormats IWICBitmapCodecInfo_GetColorManagementVersion IWICBitmapCodecInfo_GetDeviceManufacturer IWICBitmapCodecInfo_GetDeviceModels IWICBitmapCodecInfo_GetMimeTypes IWICBitmapCodecInfo_GetFileExtensions IWICBitmapCodecInfo_DoesSupportAnimation IWICBitmapCodecInfo_DoesSupportChromakey IWICBitmapCodecInfo_DoesSupportLossless IWICBitmapCodecInfo_DoesSupportMultiframe IWICBitmapCodecInfo_MatchesMimeType IWICBitmapDecoderInfo_GetPatterns IWICBitmapDecoderInfo_MatchesPattern IWICBitmapDecoderInfo_CreateInstance IWICBitmapEncoderInfo_CreateInstance"),
        ("wapiformatinfo", r"wapiformatinfo", "IWICFormatConverterInfo_GetPixelFormats IWICFormatConverterInfo_CreateInstance IWICPixelFormatInfo_GetFormatGUID IWICPixelFormatInfo_GetColorContext IWICPixelFormatInfo_GetBitsPerPixel IWICPixelFormatInfo_GetChannelCount IWICPixelFormatInfo_GetChannelMask IWICPixelFormatInfo2_SupportsTransparency IWICPixelFormatInfo2_GetNumericRepresentation"),
        ("wapimetainfo", r"wapimetainfo", "IWICMetadataHandlerInfo_GetMetadataFormat IWICMetadataHandlerInfo_GetContainerFormats IWICMetadataHandlerInfo_GetDeviceManufacturer IWICMetadataHandlerInfo_GetDeviceModels IWICMetadataHandlerInfo_DoesRequireFullStream IWICMetadataHandlerInfo_DoesSupportPadding IWICMetadataHandlerInfo_DoesRequireFixedSize IWICMetadataReaderInfo_GetPatterns IWICMetadataReaderInfo_MatchesPattern IWICMetadataReaderInfo_CreateInstance IWICMetadataWriterInfo_GetHeader IWICMetadataWriterInfo_CreateInstance"),
        ("wapimetadata", r"wapimetadata", "IWICComponentFactory_CreateMetadataReader IWICComponentFactory_CreateMetadataWriter IWICComponentFactory_CreateMetadataWriterFromReader IWICComponentFactory_CreateMetadataReaderFromContainer IWICComponentFactory_CreateEncoderPropertyBag IWICMetadataReader_GetMetadataFormat IWICMetadataReader_GetMetadataHandlerInfo IWICMetadataReader_GetCount IWICMetadataReader_GetValueByIndex IWICMetadataReader_GetValue IWICMetadataReader_GetEnumerator IWICMetadataWriter_SetValue IWICMetadataWriter_SetValueByIndex IWICMetadataWriter_RemoveValue IWICMetadataWriter_RemoveValueByIndex IWICEnumMetadataItem_Next IWICEnumMetadataItem_Skip IWICEnumMetadataItem_Reset IWICEnumMetadataItem_Clone WICMatchMetadataContent WICSerializeMetadataContent WICGetMetadataContentSize"),
        ("wapimetablock", r"wapimetablock", "IWICMetadataBlockReader_GetContainerFormat IWICMetadataBlockReader_GetCount IWICMetadataBlockReader_GetReaderByIndex IWICMetadataBlockReader_GetEnumerator IWICMetadataBlockWriter_InitializeFromBlockReader IWICMetadataBlockWriter_GetWriterByIndex IWICMetadataBlockWriter_AddWriter IWICMetadataBlockWriter_SetWriterByIndex IWICMetadataBlockWriter_RemoveWriterByIndex"),
        ("wapimetaquery", r"wapimetaquery", "IWICMetadataQueryReader_GetContainerFormat IWICMetadataQueryReader_GetLocation IWICMetadataQueryReader_GetMetadataByName IWICMetadataQueryReader_GetEnumerator IWICMetadataQueryWriter_SetMetadataByName IWICMetadataQueryWriter_RemoveMetadataByName IWICComponentFactory_CreateQueryReaderFromBlockReader IWICComponentFactory_CreateQueryWriterFromBlockWriter"),
        ("wapidecoder", r"wapidecoder", "IWICBitmapDecoder_QueryCapability IWICBitmapDecoder_Initialize IWICBitmapDecoder_GetContainerFormat IWICBitmapDecoder_GetDecoderInfo IWICBitmapDecoder_CopyPalette IWICBitmapDecoder_GetMetadataQueryReader IWICBitmapDecoder_GetPreview IWICBitmapDecoder_GetColorContexts IWICBitmapDecoder_GetThumbnail IWICBitmapDecoder_GetFrameCount IWICBitmapDecoder_GetFrame IWICBitmapFrameDecode_GetMetadataQueryReader IWICBitmapFrameDecode_GetColorContexts IWICBitmapFrameDecode_GetThumbnail"),
        ("wapiencoder", r"wapiencoder", "IWICBitmapEncoder_Initialize IWICBitmapEncoder_GetContainerFormat IWICBitmapEncoder_GetEncoderInfo IWICBitmapEncoder_SetColorContexts IWICBitmapEncoder_SetPalette IWICBitmapEncoder_SetThumbnail IWICBitmapEncoder_SetPreview IWICBitmapEncoder_CreateNewFrame IWICBitmapEncoder_Commit IWICBitmapEncoder_GetMetadataQueryWriter IWICBitmapFrameEncode_Initialize IWICBitmapFrameEncode_SetSize IWICBitmapFrameEncode_SetResolution IWICBitmapFrameEncode_SetPixelFormat IWICBitmapFrameEncode_SetColorContexts IWICBitmapFrameEncode_SetPalette IWICBitmapFrameEncode_SetThumbnail IWICBitmapFrameEncode_WritePixels IWICBitmapFrameEncode_WriteSource IWICBitmapFrameEncode_Commit IWICBitmapFrameEncode_GetMetadataQueryWriter"),
        ("wapitransform", r"wapitransform", "IWICBitmapSourceTransform_CopyPixels IWICBitmapSourceTransform_GetClosestSize IWICBitmapSourceTransform_GetClosestPixelFormat IWICBitmapSourceTransform_DoesSupportTransform IWICProgressiveLevelControl_GetLevelCount IWICProgressiveLevelControl_GetCurrentLevel IWICProgressiveLevelControl_SetCurrentLevel IWICStreamProvider_GetStream IWICStreamProvider_GetPersistOptions IWICStreamProvider_GetPreferredVendorGUID IWICStreamProvider_RefreshStream"),
        ("wapidds", r"wapidds", "IWICDdsDecoder_GetParameters IWICDdsDecoder_GetFrame IWICDdsFrameDecode_GetSizeInBlocks IWICDdsFrameDecode_GetFormatInfo IWICDdsFrameDecode_CopyBlocks IWICDdsEncoder_SetParameters IWICDdsEncoder_GetParameters IWICDdsEncoder_CreateNewFrame"),
        ("wapijpeg", r"wapijpeg", "IWICJpegFrameDecode_DoesSupportIndexing IWICJpegFrameDecode_SetIndexing IWICJpegFrameDecode_ClearIndexing IWICJpegFrameDecode_GetAcHuffmanTable IWICJpegFrameDecode_GetDcHuffmanTable IWICJpegFrameDecode_GetQuantizationTable IWICJpegFrameDecode_GetFrameHeader IWICJpegFrameDecode_GetScanHeader IWICJpegFrameDecode_CopyScan IWICJpegFrameDecode_CopyMinimalStream IWICPlanarBitmapSourceTransform_DoesSupportTransform IWICPlanarBitmapSourceTransform_CopyPixels IWICJpegFrameEncode_GetAcHuffmanTable IWICJpegFrameEncode_GetDcHuffmanTable IWICJpegFrameEncode_GetQuantizationTable IWICJpegFrameEncode_WriteScan IWICPlanarBitmapFrameEncode_WritePixels IWICPlanarBitmapFrameEncode_WriteSource"),
        ("wapifastpersist", r"wapifastpersist", "IWICFastMetadataEncoder_Commit IWICFastMetadataEncoder_GetMetadataQueryWriter IWICPersistStream_LoadEx IWICPersistStream_SaveEx"),
        ("wapitoneplanar", r"wapitoneplanar", "IWICImagingFactory3_CreateBitmapToneMapper IWICBitmapToneMapper_InitializeForHdrTarget IWICBitmapToneMapper_InitializeForSdrTarget IWICPlanarFormatConverter_Initialize IWICPlanarFormatConverter_CanConvert"),
        ("wapidisplay", r"wapidisplay", "IWICBitmapSourceTransform2_GetColorContextsForPixelFormat IWICDisplayAdaptationControl_DoesSupportChangingMaxLuminance IWICDisplayAdaptationControl_SetDisplayMaxLuminance IWICDisplayAdaptationControl_GetDisplayMaxLuminance"),
    ],
    "wicpalette": [
        (
            "wpalette",
            r"wpalette(?= 00000000)",
            "IWICImagingFactory_CreatePalette IWICPalette_InitializePredefined IWICPalette_GetColors IWICPalette_GetType "
            "IWICPalette_IsBlackWhite IWICPalette_IsGrayscale IWICPalette_HasAlpha",
        ),
        (
            "wsrcpal",
            r"wsrcpal(?= 00000000)",
            "IWICImagingFactory_CreatePalette IWICBitmapSource_CopyPalette "
            "IWICPalette_GetColors IWICPalette_GetType IWICPalette_IsBlackWhite "
            "IWICPalette_IsGrayscale IWICPalette_HasAlpha",
        ),
    ],
}

def extend_rules(extra):
    for suite, rules in extra.items():
        RULES.setdefault(suite, []).extend(rules)


extend_rules(D3D9_MORE_RULES)
extend_rules(D3D10_RULES)
extend_rules(D3D11_RULES)
extend_rules(D3D11_PARTIAL_RULES)
extend_rules(D3D12_RULES)
extend_rules(D3D12_MORE_RULES)
extend_rules(DXGI_RULES)
extend_rules(DCOMP_RULES)
extend_rules(XAUDIO2_RULES)
extend_rules(D3DX9_RULES)


# Measured crash-ended suites: only the complete prefix before the final output case
# contributes evidence. The source digest pins both the case order and linked runner.
EXPECTED_CRASHES = {
    ("d3d10draw", "32"): (
        139,
        "probe-filter-r8g8b8a8-uint",
        "1634938c9b084c8d11e39c6e96bc7754922b3ad3864948e512e3a72fac3ecf01",
        (),
    ),
    ("d3d10draw", "64"): (
        139,
        "probe-filter-r8g8b8a8-uint",
        "1634938c9b084c8d11e39c6e96bc7754922b3ad3864948e512e3a72fac3ecf01",
        (),
    ),
    ("d3d10res", "32"): (
        127,
        "x86-usageff-0",
        "c97e203f3e59b8f852d513b43d2d33b6673d1a29d844920d786f7cab9682ae4c",
        ("x86-usage-cpu-0",),
    ),
    ("d3d11draw", "32"): (
        127,
        "probe-topology-33",
        "1de0ca2acc5039c271c06fb8c49227ef5792e1b4da3670cf3fe99eed573cca48",
        (),
    ),
    ("d3d11draw", "64"): (
        127,
        "probe-topology-33",
        "1de0ca2acc5039c271c06fb8c49227ef5792e1b4da3670cf3fe99eed573cca48",
        (),
    ),
    ("d3d11res", "32"): (
        127,
        "x86-usageff-0",
        "76b59782341a143edd7774bd14754887022993b233e3fa325bb28ff5d60cf4f2",
        (),
    ),
    # The x64 d3dx9_43.dll faults inside D3DXLoadSurfaceFromMemory compressing to DXT
    # (reproduced in the library with valid arguments; the x86 library completes it).
    ("d3dx9load", "64"): (
        139,
        "loadtex-dxt-negindex",
        "7dcfcc0b2c779647f9de0e7ecbb0a07d7d7472badf6e814f7bec46d2416e5ad4",
        (),
    ),
}


def architectures(text):
    for bits, skip in [("32", "# x64 only"), ("64", "# x86 only")]:
        if not any(line.startswith(skip) for line in text.splitlines()):
            yield bits


def fnv(data):
    n = 0xCBF29CE484222325
    for b in data:
        n = ((n ^ b) * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{n:016x}"


def source_digest(root, suite):
    h = hashlib.sha256()
    files = sorted(f for f in (root / "runner").iterdir() if f.suffix in (".c", ".h") or f.name == "build.sh")
    for f in [root / "cases" / (suite + ".txt"), *files]:
        h.update(f.name.encode() + b"\0" + f.read_bytes())
    return h.hexdigest()


def cases(text):
    groups = {}
    group = None
    for line, value in enumerate(text.splitlines(), 1):
        if value.startswith("case "):
            key = value.split()[1]
            if key in groups:
                raise ValueError(f"duplicate case {key}")
            group = groups[key] = (line, [])
        elif group is not None and value and not value.startswith("#") and value not in ("done", "end"):
            group[1].append((line, value))
    return groups


def validate_crash_prefix(suite, arch, exit_status, source_hash, digest, stdout, inputs):
    """Validate one explicitly allowed crash-ended golden and return its excluded case."""
    try:
        expected_exit, final_case, expected_digest, unrun_tail = EXPECTED_CRASHES[suite, arch]
    except KeyError as exc:
        raise ValueError(f"unlisted Windows crash {suite}-{arch}") from exc

    name = suite + "-" + arch
    if exit_status != str(expected_exit):
        raise ValueError(f"unexpected Windows exit status {exit_status} for {name}")
    if digest != expected_digest or source_hash != digest:
        raise ValueError(f"stale or unreviewed Windows crash source {name}")

    text = stdout.decode("utf8")
    lines = text.splitlines()
    if not lines or lines[0] != "kikizake " + suite:
        raise ValueError(f"wrong Windows golden header {name}")
    if any(line.strip() == "done" for line in lines):
        raise ValueError(f"crash-ended Windows golden unexpectedly completed {name}")

    output_cases = cases(text)
    input_names = list(inputs)
    output_names = list(output_cases)
    try:
        crash_at = input_names.index(final_case)
    except ValueError as exc:
        raise ValueError(f"Windows crash case mismatch {name}: {final_case} absent from input") from exc
    if input_names[crash_at + 1 :] != list(unrun_tail):
        raise ValueError(f"Windows unrun case suffix mismatch {name}")
    if output_names != input_names[: crash_at + 1]:
        raise ValueError(f"Windows case order mismatch {name}")
    if not output_names or output_names[-1] != final_case:
        raise ValueError(f"Windows crash case mismatch {name}: expected final output case {final_case}")
    return final_case, unrun_tail


def check_header(header, name, digest, case_hash, recorder):
    fields = header.split()
    if len(fields) != 15 or fields[:3] != ["kikizake", "calls", name]:
        raise ValueError(f"wrong trace header {name}")
    items = dict(zip(fields[3::2], fields[4::2]))
    if (
        items.get("src") != digest
        or items.get("cases") != case_hash
        or items.get("shirusu") != recorder
        or items.get("other") != "0"
        or items.get("stdout") not in ("same", "repeated", "truncated", "differ")
        or int(items["events"]) <= 0
    ):
        raise ValueError(f"stale or invalid Windows trace {name}")


def trace_rows(lines):
    quality = "same"
    events = []
    for line, value in lines:
        if value.startswith("out "):
            if value not in ("out truncated", "out repeated", "out differ") or quality != "same":
                raise ValueError(f"invalid or conflicting Windows output marker at line {line}")
            quality = value.split()[1]
        elif value.startswith("bad "):
            return []
        else:
            m = re.fullmatch(r"(\w+)\(.*\) = (.+)", value)
            if not m:
                raise ValueError(f"unknown trace line {line}: {value[:80]}")
            if not m[2].startswith(("?", "<")):
                events.append((m[1], line, value))
    return [(name, line, value, quality) for name, line, value in events]


def pen_settings(parts):
    """One result per option, even after a previous option failed."""
    widths = {"dash": 2, "cap": 4, "join": 2, "align": 2, "miter": 2, "dashoff": 2, "arrowcap": 6}
    options = []
    i = 4
    while i < len(parts):
        op = parts[i]
        if op in ("dasharray", "compound", "customcap"):
            offset = 9 if op == "customcap" else 1
            if i + offset >= len(parts) or not parts[i + offset].isdecimal():
                return None
            count = int(parts[i + offset])
            if count > 16:
                return None
            size = 10 + 2 * count if op == "customcap" else 2 + count
        else:
            size = widths.get(op, 0)
        if not size or i + size > len(parts):
            return None
        options.append(parts[i:i + size])
        i += size
    return options


def pen_calls(lines, output):
    commands = [(i, v.split()) for i, v in lines if v.startswith("gppen ")]
    answers = [(i, v) for i, v in output if v.startswith("pen ")]
    if len(commands) != 1 or len(answers) != 1:
        return
    (cmd, parts), (ln, reply) = commands[0], answers[0]
    if not re.fullmatch(r"pen 0(?: [0-9]+)*", reply):
        return
    options = pen_settings(parts)
    status = reply.split()[2:]
    if options is None or len(options) != len(status):
        return
    for option, result in zip(options, status):
        if option[0] in ("arrowcap", "customcap"):
            # A single nonzero status cannot identify the failed call in a cap chain.
            if result != "0" or option[1] not in ("0", "1"):
                continue
            yield "gppen start" if option[1] == "0" else "gppen end", cmd, ln, reply
        yield "gppen " + option[0], cmd, ln, reply


def shape_calls(lines, output):
    # Each reply covers setup and the drawing call together. Only a final
    # success proves that execution reached the selected shape.
    commands = [(i, v.split()) for i, v in lines if v.startswith("gpshape ")]
    answers = [(i, v) for i, v in output if v.startswith(("shape ", "gpshape "))]
    if len(commands) != len(answers):
        return
    for (cmd, parts), (ln, reply) in zip(commands, answers):
        if len(parts) < 10 or reply != "shape 0 0":
            continue
        if parts[4].isdecimal():
            yield "gpshape matrix", cmd, ln, reply
        yield f"gpshape {parts[2]} {parts[9]}", cmd, ln, reply


def path_points(lines, output):
    commands = [i for i, v in lines if v.startswith("gppathinfo ")]
    info = [i for i, (_, v) in enumerate(output) if v.startswith(("pathinfo ", "gppathinfo "))]
    if len(commands) != len(info):
        return
    for cmd, index in zip(commands, info):
        count = re.fullmatch(r"pathinfo 0 ([0-9]+)", output[index][1])
        if not count or not 1 <= int(count[1]) <= 4096 or index + 1 >= len(output):
            continue
        ln, points = output[index + 1]
        if re.fullmatch(r"pathpts 0 0(?: [0-9a-f]{2} [0-9a-f]{8} [0-9a-f]{8}){" + count[1] + "}", points):
            yield cmd, ln, points


def alpha_result(lines, output):
    """Only one command in this blend sequence can produce the ret line."""
    if len(lines) < 2 or not lines[-2][1].startswith("alphablend "):
        return []
    cmd, call = lines[-2]
    args = call.split()
    if len(args) != 13 or lines[-1][1].split() != ["dump", args[1]]:
        return []
    setup = [op.split()[0] for _, op in lines[:-2]]
    if set(setup) - {"dib", "fill", "poke", "clip"}:
        return []
    pos = setup.count("clip")
    if len(output) < pos + 2 or any(not s.startswith("clip ") for _, s in output[:pos]):
        return []
    ln, reply = output[pos]
    if reply not in ("ret 0", "ret 1") or not output[pos + 1][1].startswith(f"px {args[1]} "):
        return []
    if sum(s.startswith("ret ") for _, s in output) != 1:
        return []
    return [("GdiAlphaBlend", cmd, ln, reply)]


def bound(lines, output, rules):
    shapes = None
    pens = None
    for rule in rules:
        prefix, label, symbols = rule[:3]
        if prefix.startswith("gppen "):
            if pens is None:
                pens = list(pen_calls(lines, output))
            for selector, cmd, ln, reply in pens:
                if selector == prefix:
                    for symbol in symbols.split():
                        yield symbol, cmd, ln, reply
            continue
        if prefix.startswith("gpshape "):
            if shapes is None:
                shapes = list(shape_calls(lines, output))
            for selector, cmd, ln, reply in shapes:
                if selector == prefix and reply == label:
                    yield symbols, cmd, ln, reply
            continue
        if prefix == "gppathinfo" and label == "pathpts 0 0":
            for cmd, ln, reply in path_points(lines, output):
                for symbol in symbols.split():
                    yield symbol, cmd, ln, reply
            continue
        if prefix.startswith("gpadd ") or prefix in ("gpbrush 0 hatch", "gpfillpath"):
            # A line, an arc and a close all print the same status label.
            # Pair the complete stream in order before filtering by operation.
            command = prefix.split()[0] + " "
            commands = [(i, v) for i, v in lines if v.startswith(command)]
            answers = [(i, v) for i, v in output if v.startswith((command[2:], command))]
            if len(commands) == len(answers):
                for (cmd, op), (ln, reply) in zip(commands, answers):
                    if (op == prefix or op.startswith(prefix + " ")) and re.fullmatch(label, reply):
                        yield symbols, cmd, ln, reply
            continue
        full = len(rule) > 3 and rule[3]
        command = next((i for i, v in lines if v == prefix or v.startswith(prefix + " ")), None)
        if not command:
            continue
        result = next(
            (
                (i, v)
                for i, v in output
                if (
                    v == "device ok"
                    if label == "device ok"
                    else re.fullmatch(label, v)
                    if full
                    else re.match(label + r" -?[0-9a-fA-F]+(?: |$)", v)
                )
            ),
            None,
        )
        if result:
            for symbol in symbols.split():
                yield symbol, command, *result


def unbound(root, rules):
    """The rules no recorded answer satisfies: a label that cannot match gives no evidence and no error."""
    live = {rule: False for suite in rules.values() for rule in suite}
    for suite, own in rules.items():
        data = (root / "cases" / (suite + ".txt")).read_text(encoding="utf8")
        inputs = cases(data)
        for arch in architectures(data):
            gold = cases((root / "golden" / f"{suite}-{arch}" / "stdout.txt").read_text(encoding="utf8"))
            for case, (_, output) in gold.items():
                for rule in own:
                    live[rule] = live[rule] or any(bound(inputs[case][1], output, [rule]))
    return {rule for rule, used in live.items() if not used}


PROBE_COMMON = ("probe.h", "fpu53.c", "ja.manifest", "ja.rc", "build.sh")


def probe_sources(root, probe):
    base = re.sub(r"-(32|64)$", "", probe)
    directory = root / "probes"
    own = [directory / "src" / (base + ".c")]
    own += [p for x in ("_data.h", ".rc") if (p := directory / "src" / (base + x)).exists()]
    return own + [directory / x for x in PROBE_COMMON]


def probe_src_hash(root, probe):
    h = hashlib.sha256()
    for path in probe_sources(root, probe):
        h.update(path.name.encode() + b"\0" + path.read_bytes())
    return h.hexdigest()


def probe_text(root, probe):
    return (root / "probes" / "src" / (probe + ".c")).read_text(encoding="utf8")


def probe_arches(root, probe):
    if re.search(r"^ \* arch: 32\b", probe_text(root, probe), re.M):
        return ("32",)
    return ("32", "64")


def probe_calls(root, probe):
    import catalog as catalog_module

    calls = {}
    for symbol, _, line in catalog_module.tokens(probe_text(root, probe)):
        calls.setdefault(symbol, []).append(line)
    return calls


def probe_output(root, probe, arch):
    path = root / "golden" / "probes" / f"{probe}-{arch}"
    if not path.is_dir():
        raise ValueError(f"missing Windows probe recording {probe}-{arch}")
    if (path / "src").read_text().strip() != probe_src_hash(root, probe):
        raise ValueError(f"missing or stale Windows probe recording {probe}-{arch}")
    if (path / "exit").read_text().strip() != "0":
        raise ValueError(f"incomplete Windows probe recording {probe}-{arch}")
    text = (path / "stdout.txt").read_text(encoding="latin-1")
    return list(enumerate(text.splitlines(), 1))


def probe_bound(root, probe, rule, arch):
    label, symbols = rule
    calls = probe_calls(root, probe)
    for symbol in symbols.split():
        if symbol not in calls:
            raise ValueError(f"probe/{probe} does not call {symbol}")
    output = probe_output(root, probe, arch)
    result = next(((i, v) for i, v in output if re.fullmatch(label, v)), None)
    if not result:
        return []
    return [(symbol, calls[symbol][0], *result) for symbol in symbols.split()]


def reviewed_x86(root, probe):
    digest, bind = X86_PROBES[probe]
    if probe_src_hash(root, probe) != digest:
        raise ValueError(f"unreviewed x86 probe source: {probe}")
    source = probe_text(root, probe)
    output = probe_output(root, probe, "32")
    rows = bind(source, output)
    if probe == "gdipbrush":
        rows.extend(gdipbrush_images.bind(source, output))
    return rows


def probe_marker_calls(root, probe):
    """MEASURE(symbol, call) invocations in which the measured call names the same symbol."""
    calls = {}
    for ln, line in enumerate(probe_text(root, probe).splitlines(), 1):
        if line.lstrip().startswith("#"):
            continue
        match = re.search(r"\bMEASURE\(\s*([A-Za-z_]\w*)\s*,\s*(.*)\)\s*;", line)
        if not match:
            continue
        symbol, expression = match.groups()
        if not re.search(rf"(?<![A-Za-z0-9_]){re.escape(symbol)}\s*\(", expression):
            raise ValueError(f"probe/{probe} measurement line {ln} does not call {symbol}")
        calls.setdefault(symbol, []).append(ln)
    return calls


def probe_marker_bound(root, probe, arch):
    """API-marker output lines in a completed recording, with their source call lines."""
    calls = probe_marker_calls(root, probe)
    found = []
    for ln, line in probe_output(root, probe, arch):
        if not line.startswith("api "):
            continue
        match = re.fullmatch(r"api ([A-Za-z_]\w*) ([0-9a-f]{8})", line)
        if not match:
            raise ValueError(f"malformed API marker in probe/{probe}-{arch}: {line}")
        symbol = match[1]
        if symbol not in calls:
            raise ValueError(f"probe/{probe} reports {symbol} without calling it")
        found.append((symbol, calls[symbol][0], ln, line))
    return found


def probe_unbound(root, rules=PROBE_RULES):
    live = {rule: False for own in rules.values() for rule in own}
    for probe, own in rules.items():
        for arch in probe_arches(root, probe):
            for rule in own:
                live[rule] = live[rule] or bool(probe_bound(root, probe, rule, arch))
    return {rule for rule, used in live.items() if not used}


def collect(root, catalog):
    recorded = [
        s
        for s in (root / "spec/calls-suites.txt").read_text(encoding="utf8").splitlines()
        if s and not s.startswith("#")
    ]
    recorder = (root / "shirusu.rev").read_text().strip()
    evidence = {}
    stats = Counter()
    checks = []

    def store(symbol, mode, arch, suite, case, input_loc, sample, gold_loc, result, probe=False):
        keys = catalog.resolve(symbol)
        if len(keys) != 1:
            catalog.extra.setdefault(symbol, ("unmapped", sample))
            key = ("", "", symbol)
        else:
            key = next(iter(keys))
            # COM methods are dispatched through vtables, so their names do not occur
            # in runner source for the static import/lookup scanner to discover.
            if mode == "golden" and key[1] == "" and key not in catalog.source and not probe:
                raise ValueError(f"unbound source {symbol}")
        identity = key, arch, mode
        if identity not in evidence:
            evidence[identity] = [0, suite, case, input_loc, sample, gold_loc, result[:180], set()]
        evidence[identity][0] += 1
        evidence[identity][7].add((suite, case))

    def add(symbol, mode, sample, result, source_line=""):
        store(
            symbol,
            mode,
            arch,
            suite,
            case,
            source_line or f"{casepath}#L{inputs[case][0]}",
            sample,
            f"{goldpath}/stdout.txt#L{gold[case][0]}",
            result,
        )

    crash_suites = {suite for suite, _ in EXPECTED_CRASHES}
    for suite in sorted(set(recorded) | set(RULES) | crash_suites):
        digest = source_digest(root, suite)
        casepath = f"cases/{suite}.txt"
        data = (root / casepath).read_bytes()
        inputs = cases(data.decode("utf8"))
        case_hash = fnv(data)
        for arch in architectures(data.decode("utf8")):
            name = suite + "-" + arch
            goldpath = f"golden/{name}"
            directory = root / goldpath
            stdout = (directory / "stdout.txt").read_bytes()
            source_hash = (directory / "src").read_text().strip()
            exit_status = (directory / "exit").read_text().strip()
            excluded_crash_case = None
            unrun_input_cases = ()
            if (suite, arch) in EXPECTED_CRASHES:
                excluded_crash_case, unrun_input_cases = validate_crash_prefix(
                    suite, arch, exit_status, source_hash, digest, stdout, inputs
                )
                gold = cases(stdout.decode("utf8"))
            else:
                if (
                    source_hash != digest
                    or exit_status != "0"
                    or not stdout.startswith(("kikizake " + suite + "\r").encode())
                    and not stdout.startswith(("kikizake " + suite + "\n").encode())
                    or not stdout.rstrip().endswith(b"\ndone")
                ):
                    raise ValueError(f"missing, stale or incomplete Windows golden {name}")
                gold = cases(stdout.decode("utf8"))
                if list(gold) != list(inputs):
                    raise ValueError(f"Windows case order mismatch {name}")
            trace = {}
            tracehash = ""
            if suite in recorded:
                path = f"calls/{name}.txt"
                raw = (root / path).read_bytes()
                tracehash = hashlib.sha256(raw).hexdigest()
                text = raw.decode("utf8")
                check_header(text.splitlines()[0], name, digest, case_hash, recorder)
                trace = cases(text)
                if list(trace) != list(inputs):
                    raise ValueError(f"case order mismatch {name}")
            checks.append(
                (
                    name,
                    len(inputs),
                    len(gold),
                    len(gold) - bool(excluded_crash_case),
                    exit_status,
                    excluded_crash_case or "",
                    ",".join(unrun_input_cases),
                    digest,
                    hashlib.sha256(stdout).hexdigest(),
                    tracehash,
                )
            )
            for case, (line, output) in gold.items():
                if case == excluded_crash_case:
                    continue
                if any(s.startswith("bad line ") for _, s in output):
                    stats["bad"] += 1
                    continue
                if trace:
                    for api, ln, result, quality in trace_rows(trace[case][1]):
                        stats[quality] += 1
                        add(api, quality, f"{path}#L{ln}", result)
                if suite == "d3d10res" and arch == "32":
                    for api, cmd, ln, result in d3d10_readbacks(case, inputs[case][1], output):
                        add(api, "golden", f"{goldpath}/stdout.txt#L{ln}", result, f"{casepath}#L{cmd}")
                if suite in ("d3d10res", "d3d10draw") and arch == "32":
                    for api, cmd, ln, result in d3d10state_results.bind(suite, case, inputs[case][1], output):
                        add(api, "golden", f"{goldpath}/stdout.txt#L{ln}", result, f"{casepath}#L{cmd}")
                if suite == "d3d9" and arch == "32":
                    for api, cmd, ln, result in d3d9set_results.setters(case, inputs[case][1], output):
                        add(api, "golden", f"{goldpath}/stdout.txt#L{ln}", result, f"{casepath}#L{cmd}")
                if suite == "blend" and arch == "32":
                    for api, cmd, ln, result in alpha_result(inputs[case][1], output):
                        add(api, "golden", f"{goldpath}/stdout.txt#L{ln}", result, f"{casepath}#L{cmd}")
                if suite == "opengl" and arch == "32":
                    gl_rows = opengl_results.bind(case, inputs[case][1], output)
                    gl_rows.extend(opengl_state.bind(case, inputs[case][1], output))
                    gl_rows.extend(opengl_queries.bind(case, inputs[case][1], output))
                    gl_rows.extend(opengl_buffers.bind(case, inputs[case][1], output))
                    for api, cmd, ln, result in gl_rows:
                        add(api, "golden", f"{goldpath}/stdout.txt#L{ln}", result, f"{casepath}#L{cmd}")
                for api, cmd, ln, result in bound(inputs[case][1], output, RULES.get(suite, [])):
                    add(api, "golden", f"{goldpath}/stdout.txt#L{ln}", result, f"{casepath}#L{cmd}")
    for probe, own in PROBE_RULES.items():
        for arch in probe_arches(root, probe):
            for rule in own:
                for api, source_line, ln, result in probe_bound(root, probe, rule, arch):
                    record = f"golden/probes/{probe}-{arch}/stdout.txt#L{ln}"
                    store(
                        api,
                        "golden",
                        arch,
                        f"probe/{probe}",
                        probe,
                        f"probes/src/{probe}.c#L{source_line}",
                        record,
                        record,
                        result,
                        probe=True,
                    )
    for probe in (*MARKER_PROBES, *X86_PROBES):
        for arch in (("32",) if probe in X86_PROBES else probe_arches(root, probe)):
            bindings = reviewed_x86(root, probe) if probe in X86_PROBES else probe_marker_bound(root, probe, arch)
            for api, source_line, ln, result in bindings:
                if len(catalog.resolve(api)) != 1:
                    raise ValueError(f"probe/{probe} result does not resolve uniquely: {api}")
                record = f"golden/probes/{probe}-{arch}/stdout.txt#L{ln}"
                golden = record
                if probe == "gl" and result.startswith("image "):
                    golden = gl_results.image_path(root, result)
                elif probe == "gdi" and result.startswith("image "):
                    golden = gdi_images.image_path(root, result)
                elif probe == "gdipbrush" and result.startswith("image "):
                    golden = gdipbrush_images.image_path(root, result)
                store(
                    api,
                    "golden",
                    arch,
                    f"probe/{probe}",
                    probe,
                    f"probes/src/{probe}.c#L{source_line}",
                    record,
                    golden,
                    result,
                    probe=True,
                )
    return evidence, checks, stats
