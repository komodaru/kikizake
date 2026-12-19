//! Native D3D11 shader creation coverage using compiler-produced shader-model-4/5 bytecode.
//!
//! Both the compiler and D3D11 runtime are loaded dynamically so machines without
//! either optional DLL can explicitly skip this integration test.

#![cfg(windows)]

use std::{ffi::c_void, mem::transmute_copy, ptr};

type HResult = i32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &str) -> Option<Self> {
        let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: `name` is a nul-terminated UTF-16 DLL name.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryW and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn null() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn is_non_null(&self) -> bool {
        !self.0.is_null()
    }

    fn bytes(&self) -> &[u8] {
        assert!(self.is_non_null(), "D3DCompile returned a null blob");
        // ID3DBlob declares GetBufferPointer at slot 3 and GetBufferSize at slot 4.
        type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
        type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;

        // SAFETY: this is a live ID3DBlob and its documented vtable has those methods.
        unsafe {
            let vtable = *(self.0 as *mut *const *const c_void);
            let get_buffer_pointer: GetBufferPointer = transmute_copy(&*vtable.add(3));
            let get_buffer_size: GetBufferSize = transmute_copy(&*vtable.add(4));
            let len = get_buffer_size(self.0);
            if len == 0 {
                return &[];
            }
            let data = get_buffer_pointer(self.0).cast::<u8>();
            assert!(
                !data.is_null(),
                "D3DCompile returned a blob with a null buffer"
            );
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // IUnknown::Release is vtable slot 2.
            // SAFETY: the pointer is an owned COM interface reference.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute_copy(&*vtable.add(2));
                release(self.0);
            }
        }
    }
}

type D3DCompile = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const i8,
    *const c_void,
    *mut c_void,
    *const i8,
    *const i8,
    u32,
    u32,
    *mut *mut c_void,
    *mut *mut c_void,
) -> HResult;

type D3D11CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> HResult;

type CreateShader = unsafe extern "system" fn(
    *mut c_void,
    *const c_void,
    usize,
    *mut c_void,
    *mut *mut c_void,
) -> HResult;

#[repr(C)]
struct BufferDesc {
    byte_width: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
    structure_byte_stride: u32,
}

#[repr(C)]
struct SubresourceData {
    system_memory: *const c_void,
    system_memory_pitch: u32,
    system_memory_slice_pitch: u32,
}

type CreateBuffer = unsafe extern "system" fn(
    *mut c_void,
    *const BufferDesc,
    *const SubresourceData,
    *mut *mut c_void,
) -> HResult;
type DispatchIndirect = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);

fn resolve<T: Copy>(address: *mut c_void) -> T {
    assert_eq!(
        std::mem::size_of::<T>(),
        std::mem::size_of_val(&address),
        "resolved function pointer has an unexpected ABI size"
    );
    // SAFETY: callers resolve documented Windows exports and choose their ABI signatures.
    unsafe { transmute_copy(&address) }
}

#[test]
fn d3d11_device_creates_vertex_pixel_and_compute_shaders_from_compiled_bytecode() {
    let Some(compiler) = Module::load("d3dcompiler_47.dll") else {
        eprintln!("skipped: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(d3d11) = Module::load("d3d11.dll") else {
        eprintln!("skipped: d3d11.dll is unavailable");
        return;
    };

    let compile = compiler
        .proc(b"D3DCompile\0")
        .map(resolve::<D3DCompile>)
        .expect("d3dcompiler_47.dll is missing D3DCompile");
    let create_device = d3d11
        .proc(b"D3D11CreateDevice\0")
        .map(resolve::<D3D11CreateDevice>)
        .expect("d3d11.dll is missing D3D11CreateDevice");

    let vertex_source =
        b"float4 main(float4 position : POSITION) : SV_Position { return position; }\n";
    let pixel_source = b"float4 main() : SV_Target { return float4(1, 0, 0, 1); }\n";
    let compute_source = b"[numthreads(1, 1, 1)]\n\
        void main(uint3 id : SV_DispatchThreadID) { uint x = id.x; }\n";

    let mut vertex_bytecode = ComPtr::null();
    let mut vertex_errors = ComPtr::null();
    // SAFETY: source and output pointers are valid for this call; both outputs are guarded.
    let hr = unsafe {
        compile(
            vertex_source.as_ptr().cast(),
            vertex_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"vs_4_0".as_ptr(),
            0,
            0,
            vertex_bytecode.as_mut_ptr(),
            vertex_errors.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "D3DCompile(VS 4.0) failed: HRESULT {hr:#010x}");
    assert!(
        vertex_bytecode.is_non_null(),
        "D3DCompile(VS 4.0) succeeded with a null bytecode blob"
    );

    let mut pixel_bytecode = ComPtr::null();
    let mut pixel_errors = ComPtr::null();
    // SAFETY: source and output pointers are valid for this call; both outputs are guarded.
    let hr = unsafe {
        compile(
            pixel_source.as_ptr().cast(),
            pixel_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"ps_4_0".as_ptr(),
            0,
            0,
            pixel_bytecode.as_mut_ptr(),
            pixel_errors.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "D3DCompile(PS 4.0) failed: HRESULT {hr:#010x}");
    assert!(
        pixel_bytecode.is_non_null(),
        "D3DCompile(PS 4.0) succeeded with a null bytecode blob"
    );

    let mut compute_bytecode = ComPtr::null();
    let mut compute_errors = ComPtr::null();
    // SAFETY: source and output pointers are valid for this call; both outputs are guarded.
    let hr = unsafe {
        compile(
            compute_source.as_ptr().cast(),
            compute_source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"cs_5_0".as_ptr(),
            0,
            0,
            compute_bytecode.as_mut_ptr(),
            compute_errors.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "D3DCompile(CS 5.0) failed: HRESULT {hr:#010x}");
    assert!(
        compute_bytecode.is_non_null(),
        "D3DCompile(CS 5.0) succeeded with a null bytecode blob"
    );

    const D3D_DRIVER_TYPE_WARP: i32 = 5;
    const D3D11_SDK_VERSION: u32 = 7;
    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: null adapter plus WARP selects software rendering; output pointers are valid.
    let hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D11CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(
        device.is_non_null(),
        "D3D11CreateDevice succeeded with a null device"
    );
    assert!(
        context.is_non_null(),
        "D3D11CreateDevice succeeded with a null immediate context"
    );

    // d3d11.h ID3D11Device vtable: CreateVertexShader=12, CreatePixelShader=15,
    // and CreateComputeShader=18. Each takes optional class linkage as argument four.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // ID3D11Device::CreateBuffer is vtable slot 3.
    let create_buffer: CreateBuffer = unsafe { transmute_copy(&*device_vtable.add(3)) };
    let create_vertex_shader: CreateShader = unsafe { transmute_copy(&*device_vtable.add(12)) };
    let create_pixel_shader: CreateShader = unsafe { transmute_copy(&*device_vtable.add(15)) };
    let create_compute_shader: CreateShader = unsafe { transmute_copy(&*device_vtable.add(18)) };

    let mut vertex_shader = ComPtr::null();
    // SAFETY: the bytecode blob remains live, null class linkage is allowed, and output is guarded.
    let hr = unsafe {
        create_vertex_shader(
            device.as_ptr(),
            vertex_bytecode.bytes().as_ptr().cast(),
            vertex_bytecode.bytes().len(),
            ptr::null_mut(),
            vertex_shader.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateVertexShader failed: HRESULT {hr:#010x}"
    );
    assert!(
        vertex_shader.is_non_null(),
        "CreateVertexShader succeeded with a null shader"
    );

    let mut pixel_shader = ComPtr::null();
    // SAFETY: the bytecode blob remains live, null class linkage is allowed, and output is guarded.
    let hr = unsafe {
        create_pixel_shader(
            device.as_ptr(),
            pixel_bytecode.bytes().as_ptr().cast(),
            pixel_bytecode.bytes().len(),
            ptr::null_mut(),
            pixel_shader.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreatePixelShader failed: HRESULT {hr:#010x}"
    );
    assert!(
        pixel_shader.is_non_null(),
        "CreatePixelShader succeeded with a null shader"
    );

    let mut compute_shader = ComPtr::null();
    // SAFETY: the bytecode blob remains live, null class linkage is allowed, and output is guarded.
    let hr = unsafe {
        create_compute_shader(
            device.as_ptr(),
            compute_bytecode.bytes().as_ptr().cast(),
            compute_bytecode.bytes().len(),
            ptr::null_mut(),
            compute_shader.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateComputeShader failed: HRESULT {hr:#010x}"
    );
    assert!(
        compute_shader.is_non_null(),
        "CreateComputeShader succeeded with a null shader"
    );

    // ID3D11DeviceContext::CSSetShader is slot 69, Dispatch is slot 41, and
    // DispatchIndirect is slot 42.
    // The shader has no resource bindings or side effects, so one group can be
    // dispatched without depending on output memory or a particular GPU result.
    type CsSetShader = unsafe extern "system" fn(*mut c_void, *mut c_void, *const *mut c_void, u32);
    type Dispatch = unsafe extern "system" fn(*mut c_void, u32, u32, u32);
    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    let dispatch_indirect: DispatchIndirect = unsafe { transmute_copy(&*context_vtable.add(42)) };
    let cs_set_shader: CsSetShader = unsafe { transmute_copy(&*context_vtable.add(69)) };
    let dispatch: Dispatch = unsafe { transmute_copy(&*context_vtable.add(41)) };

    const INDIRECT_ARGS: [u32; 3] = [1, 1, 1];
    let buffer_desc = BufferDesc {
        byte_width: std::mem::size_of_val(&INDIRECT_ARGS) as u32,
        usage: 0, // D3D11_USAGE_DEFAULT
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0x10, // D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS
        structure_byte_stride: 0,
    };
    let initial_data = SubresourceData {
        system_memory: INDIRECT_ARGS.as_ptr().cast(),
        system_memory_pitch: 0,
        system_memory_slice_pitch: 0,
    };
    let mut indirect_args = ComPtr::null();
    // SAFETY: the descriptor and initial data match a 12-byte indirect-args
    // buffer; the returned ID3D11Buffer reference is guarded by ComPtr.
    let hr = unsafe {
        create_buffer(
            device.as_ptr(),
            &buffer_desc,
            &initial_data,
            indirect_args.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D11Device::CreateBuffer failed: HRESULT {hr:#010x}"
    );
    assert!(
        indirect_args.is_non_null(),
        "CreateBuffer succeeded with a null ID3D11Buffer"
    );

    // SAFETY: the live shader has no resource bindings; the argument buffer
    // contains one valid (1,1,1) dispatch group.
    unsafe {
        cs_set_shader(context.as_ptr(), compute_shader.as_ptr(), ptr::null(), 0);
        dispatch_indirect(context.as_ptr(), indirect_args.as_ptr(), 0);
        dispatch(context.as_ptr(), 1, 1, 1);
    }
}
