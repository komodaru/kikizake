"""D3DX 9 result bindings (d3dx9_43.dll, outside the SDK metadata catalog).

The D3DX utility functions do not resolve in the pinned Win32 metadata; they are
retained as unresolved entries. The device and surface methods they wrap do resolve.

d3dx9load-64 ends at loadtex-dxt-negindex: the x64 d3dx9_43.dll faults inside
D3DXLoadSurfaceFromMemory compressing to DXT (the harness passes valid arguments;
the fault reproduces with rax=rcx=0xffffffff in the compressor, while the x86
library completes the same input). The measured crash prefix is allowlisted in
windows.EXPECTED_CRASHES.
"""

# The load conversion itself prints only failures (`load hr`); none are recorded,
# so the D3DXLoadSurfaceFromMemory rules are dormant until a failing case is
# measured. A successful load is visible only through the surface readback, whose
# `px rt` lines are bound to the locking pair alone, matching the d3d9 bindings.
RULES = {
    "d3dx9": [
        ("x9fvfsize", "fvfsize", "D3DXGetFVFVertexSize"),
        # The element list and the failure line are distinct results.
        ("x9fvfdecl", "fvfdecl", "D3DXDeclaratorFromFVF"),
        ("x9fvfdecl", "fvfdecl hr", "D3DXDeclaratorFromFVF"),
        ("x9declfvf", "declfvf", "D3DXFVFFromDeclarator"),
        ("x9declfvf", "declfvf hr", "D3DXFVFFromDeclarator"),
        # One line carries both the stream-0 size and the declarator length.
        ("x9declsize", "declsize", "D3DXGetDeclVertexSize D3DXGetDeclLength"),
        ("x9f16", "f16", "D3DXFloat32To16Array"),
        ("x9f32", "f32", "D3DXFloat16To32Array"),
    ],
    "d3dx9load": [
        ("device", "device ok", "Direct3DCreate9 IDirect3D9_CreateDevice"),
        ("x9load", "load surface hr", "IDirect3DDevice9_CreateOffscreenPlainSurface"),
        ("x9loadtex", "load texture hr", "IDirect3DDevice9_CreateTexture"),
        ("x9load", "load hr", "D3DXLoadSurfaceFromMemory"),
        ("x9loadtex", "load hr", "D3DXLoadSurfaceFromMemory"),
        ("x9load", "px rt", "IDirect3DSurface9_LockRect IDirect3DSurface9_UnlockRect"),
        ("x9loadtex", "px rt", "IDirect3DSurface9_LockRect IDirect3DSurface9_UnlockRect"),
    ],
}
