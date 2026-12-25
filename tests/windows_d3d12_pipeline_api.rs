//! Native smoke coverage for Direct3D 12 pipeline-state, pipeline-library and
//! shader-cache-session APIs.

#![cfg(windows)]

mod native {
    pub mod d3d12_surface;
}

use native::d3d12_surface::*;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;
use std::sync::Mutex;

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn accepted(hr: HResult, operation: &str) {
    if hr < 0 {
        eprintln!("{operation}: HRESULT {hr:#010x}");
    }
}

#[repr(C)]
struct RootSignatureDesc {
    parameter_count: u32,
    parameters: *const c_void,
    static_sampler_count: u32,
    static_samplers: *const c_void,
    flags: i32,
}

#[repr(C)]
struct ShaderBytecode {
    bytecode: *const c_void,
    bytecode_length: usize,
}

#[repr(C)]
struct CachedPipelineState {
    cached_blob: *const c_void,
    cached_blob_size: usize,
}

#[repr(C)]
struct ComputePipelineStateDesc {
    root_signature: *mut c_void,
    compute_shader: ShaderBytecode,
    node_mask: u32,
    cached_pipeline_state: CachedPipelineState,
    flags: i32,
}

#[repr(C)]
struct ShaderCacheSessionDesc {
    identifier: Guid,
    mode: u32,
    flags: u32,
    maximum_in_memory_cache_size_bytes: u32,
    maximum_in_memory_cache_entries: u32,
    maximum_value_file_size_bytes: u32,
    version: u64,
}

type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;

fn blob_pointer(blob: *mut c_void) -> (*mut c_void, usize) {
    unsafe {
        let pointer: GetBufferPointer = vtable(blob, 3);
        let size: GetBufferSize = vtable(blob, 4);
        (pointer(blob), size(blob))
    }
}

/// Build a trivial but valid compute pipeline using the in-box D3D compiler.
fn create_compute_pipeline(device: *mut c_void) -> Option<(ComPtr, ComPtr, ComPtr, ComPtr)> {
    let d3d12 = Module::load(b"d3d12.dll\0")?;
    let d3dcompiler = Module::load(b"d3dcompiler_47.dll\0")?;

    type SerializeRootSignature = unsafe extern "system" fn(
        *const RootSignatureDesc,
        u32,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> HResult;
    type CreateRootSignature = unsafe extern "system" fn(
        *mut c_void,
        u32,
        *const c_void,
        usize,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult;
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
    type CreateComputePipelineState = unsafe extern "system" fn(
        *mut c_void,
        *const ComputePipelineStateDesc,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult;

    let serialize: SerializeRootSignature = d3d12.export(b"D3D12SerializeRootSignature\0")?;
    let compile: D3DCompile = d3dcompiler.export(b"D3DCompile\0")?;
    assert_eq!(size_of::<RootSignatureDesc>(), 40);

    let empty_root = RootSignatureDesc {
        parameter_count: 0,
        parameters: ptr::null(),
        static_sampler_count: 0,
        static_samplers: ptr::null(),
        flags: 0,
    };
    let mut serialized = ComPtr::null();
    let mut errors = ComPtr::null();
    // SAFETY: the root signature descriptor is valid and outputs are writable.
    let hr = unsafe { serialize(&empty_root, 1, serialized.as_mut_ptr(), errors.as_mut_ptr()) };
    if hr < 0 || serialized.is_null() {
        return None;
    }
    let (bytes, len) = blob_pointer(serialized.0);
    let mut root_signature = ComPtr::null();
    // SAFETY: device slot 16 is ID3D12Device::CreateRootSignature.
    let create_root: CreateRootSignature = unsafe { vtable(device, 16) };
    // SAFETY: the serialized blob remains alive for the call.
    let hr = unsafe {
        create_root(
            device,
            0,
            bytes,
            len,
            &IID_ID3D12ROOTSIGNATURE,
            root_signature.as_mut_ptr(),
        )
    };
    if hr < 0 || root_signature.is_null() {
        return None;
    }

    let source = b"[numthreads(1, 1, 1)] void main() { }\n";
    let mut shader = ComPtr::null();
    let mut compile_errors = ComPtr::null();
    // SAFETY: source bytes are valid and output storage is writable.
    let hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            c"main".as_ptr(),
            c"cs_5_1".as_ptr(),
            0,
            0,
            shader.as_mut_ptr(),
            compile_errors.as_mut_ptr(),
        )
    };
    if hr < 0 || shader.is_null() {
        return None;
    }
    let (shader_bytes, shader_len) = blob_pointer(shader.0);

    assert_eq!(size_of::<ShaderBytecode>(), 16);
    assert_eq!(size_of::<CachedPipelineState>(), 16);
    assert_eq!(size_of::<ComputePipelineStateDesc>(), 56);
    let desc = ComputePipelineStateDesc {
        root_signature: root_signature.0,
        compute_shader: ShaderBytecode {
            bytecode: shader_bytes,
            bytecode_length: shader_len,
        },
        node_mask: 0,
        cached_pipeline_state: CachedPipelineState {
            cached_blob: ptr::null(),
            cached_blob_size: 0,
        },
        flags: 0,
    };
    // SAFETY: device slot 11 is ID3D12Device::CreateComputePipelineState.
    let create_pipeline: CreateComputePipelineState = unsafe { vtable(device, 11) };
    let mut pipeline = ComPtr::null();
    // SAFETY: the root signature, bytecode and descriptor are live for the call.
    let hr = unsafe {
        create_pipeline(
            device,
            &desc,
            &IID_ID3D12PIPELINESTATE,
            pipeline.as_mut_ptr(),
        )
    };
    (hr >= 0 && !pipeline.is_null()).then_some((root_signature, pipeline, serialized, shader))
}

#[test]
fn d3d12_pipeline_state_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some((_root, pipeline, _serialized, _shader)) = create_compute_pipeline(device.0) else {
        skip("compute pipeline creation is unavailable");
        return;
    };

    unsafe {
        type GetCachedBlob = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
        let get_blob: GetCachedBlob = vtable(pipeline.0, 8);
        let mut cached = ComPtr::null();
        let hr = get_blob(pipeline.0, cached.as_mut_ptr());
        assert_eq!(hr, 0, "ID3D12PipelineState::GetCachedBlob failed");
        assert!(!cached.is_null(), "GetCachedBlob returned null");
        let (_bytes, len) = blob_pointer(cached.0);
        assert!(len != 0, "GetCachedBlob returned an empty blob");
    }

    let (hr, pipeline1) = pipeline.query_interface(&IID_ID3D12PIPELINESTATE1);
    if hr >= 0 {
        unsafe {
            type GetRootSignature =
                unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
            let get_root: GetRootSignature = vtable(pipeline1.0, 9);
            let mut root = ComPtr::null();
            let hr = get_root(pipeline1.0, &IID_ID3D12ROOTSIGNATURE, root.as_mut_ptr());
            accepted(hr, "ID3D12PipelineState1::GetRootSignature");
        }
    }
}

#[test]
fn d3d12_pipeline_library_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some((root, pipeline, _serialized, shader)) = create_compute_pipeline(device.0) else {
        skip("compute pipeline creation is unavailable");
        return;
    };
    let (hr, device1) = device.query_interface(&IID_ID3D12DEVICE1);
    if hr < 0 {
        skip("ID3D12Device1 is unavailable");
        return;
    }

    unsafe {
        type CreatePipelineLibrary = unsafe extern "system" fn(
            *mut c_void,
            *const c_void,
            usize,
            *const Guid,
            *mut *mut c_void,
        ) -> HResult;
        let create_library: CreatePipelineLibrary = vtable(device1.0, 44);
        let mut library = ComPtr::null();
        let hr = create_library(
            device1.0,
            ptr::null(),
            0,
            &IID_ID3D12PIPELINELIBRARY,
            library.as_mut_ptr(),
        );
        if hr < 0 || library.is_null() {
            skip("pipeline library creation is unavailable");
            return;
        }

        let name = wide("kikizake-smoke-pipeline");
        type StorePipeline =
            unsafe extern "system" fn(*mut c_void, *const u16, *mut c_void) -> HResult;
        let store: StorePipeline = vtable(library.0, 8);
        let hr = store(library.0, name.as_ptr(), pipeline.0);
        accepted(hr, "ID3D12PipelineLibrary::StorePipeline");

        type GetSerializedSize = unsafe extern "system" fn(*mut c_void) -> usize;
        let serialized_size: GetSerializedSize = vtable(library.0, 11);
        let size = serialized_size(library.0);
        type Serialize = unsafe extern "system" fn(*mut c_void, *mut c_void, usize) -> HResult;
        let serialize: Serialize = vtable(library.0, 12);
        if size != 0 {
            let mut bytes = vec![0u8; size];
            let hr = serialize(library.0, bytes.as_mut_ptr().cast(), size);
            accepted(hr, "ID3D12PipelineLibrary::Serialize");
        }

        let (shader_bytes, shader_len) = blob_pointer(shader.0);
        let compute_desc = ComputePipelineStateDesc {
            root_signature: root.0,
            compute_shader: ShaderBytecode {
                bytecode: shader_bytes,
                bytecode_length: shader_len,
            },
            node_mask: 0,
            cached_pipeline_state: CachedPipelineState {
                cached_blob: ptr::null(),
                cached_blob_size: 0,
            },
            flags: 0,
        };
        type LoadComputePipeline = unsafe extern "system" fn(
            *mut c_void,
            *const u16,
            *const ComputePipelineStateDesc,
            *const Guid,
            *mut *mut c_void,
        ) -> HResult;
        let load_compute: LoadComputePipeline = vtable(library.0, 10);
        let mut loaded_compute = ComPtr::null();
        let hr = load_compute(
            library.0,
            name.as_ptr(),
            &compute_desc,
            &IID_ID3D12PIPELINESTATE,
            loaded_compute.as_mut_ptr(),
        );
        accepted(hr, "ID3D12PipelineLibrary::LoadComputePipeline");

        let graphics_desc = [0u64; 64];
        type LoadGraphicsPipeline = unsafe extern "system" fn(
            *mut c_void,
            *const u16,
            *const c_void,
            *const Guid,
            *mut *mut c_void,
        ) -> HResult;
        let load_graphics: LoadGraphicsPipeline = vtable(library.0, 9);
        let missing = wide("kikizake-no-such-graphics-pipeline");
        let mut loaded_graphics = ComPtr::null();
        let hr = load_graphics(
            library.0,
            missing.as_ptr(),
            graphics_desc.as_ptr().cast(),
            &IID_ID3D12PIPELINESTATE,
            loaded_graphics.as_mut_ptr(),
        );
        accepted(hr, "ID3D12PipelineLibrary::LoadGraphicsPipeline");

        let (hr, library1) = library.query_interface(&IID_ID3D12PIPELINELIBRARY1);
        if hr >= 0 {
            type LoadPipeline = unsafe extern "system" fn(
                *mut c_void,
                *const u16,
                *const c_void,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            let load_pipeline: LoadPipeline = vtable(library1.0, 13);
            let stream_desc = [0u64; 2];
            let missing_stream = wide("kikizake-no-such-stream-pipeline");
            let mut loaded = ComPtr::null();
            let hr = load_pipeline(
                library1.0,
                missing_stream.as_ptr(),
                stream_desc.as_ptr().cast(),
                &IID_ID3D12PIPELINESTATE,
                loaded.as_mut_ptr(),
            );
            accepted(hr, "ID3D12PipelineLibrary1::LoadPipeline");
        }
    }
}

#[test]
fn d3d12_shader_cache_session_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    assert_eq!(size_of::<ShaderCacheSessionDesc>(), 48);
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let (hr, device9) = device.query_interface(&IID_ID3D12DEVICE9);
    if hr < 0 {
        skip("ID3D12Device9 is unavailable");
        return;
    }

    unsafe {
        type CreateShaderCacheSession = unsafe extern "system" fn(
            *mut c_void,
            *const ShaderCacheSessionDesc,
            *const Guid,
            *mut *mut c_void,
        ) -> HResult;
        let create_session: CreateShaderCacheSession = vtable(device9.0, 73);
        let desc = ShaderCacheSessionDesc {
            identifier: guid(
                0x638a9871,
                0x3a74,
                0x4740,
                [0x91, 0x89, 0x0d, 0x33, 0x55, 0x4e, 0x2d, 0x87],
            ),
            mode: 0,
            flags: 0,
            maximum_in_memory_cache_size_bytes: 0,
            maximum_in_memory_cache_entries: 0,
            maximum_value_file_size_bytes: 0,
            version: 1,
        };
        let mut session = ComPtr::null();
        let hr = create_session(
            device9.0,
            &desc,
            &IID_ID3D12SHADERCACHESESSION,
            session.as_mut_ptr(),
        );
        if hr < 0 || session.is_null() {
            skip("shader cache session creation is unavailable");
            return;
        }

        type StoreValue = unsafe extern "system" fn(
            *mut c_void,
            *const c_void,
            u32,
            *const c_void,
            u32,
        ) -> HResult;
        let store_value: StoreValue = vtable(session.0, 9);
        let key = b"key";
        let value = b"value";
        let hr = store_value(
            session.0,
            key.as_ptr().cast(),
            key.len() as u32,
            value.as_ptr().cast(),
            value.len() as u32,
        );
        accepted(hr, "ID3D12ShaderCacheSession::StoreValue");

        type FindValue = unsafe extern "system" fn(
            *mut c_void,
            *const c_void,
            u32,
            *mut c_void,
            *mut u32,
        ) -> HResult;
        let find_value: FindValue = vtable(session.0, 8);
        let mut value_size = 0u32;
        let _hr = find_value(
            session.0,
            key.as_ptr().cast(),
            key.len() as u32,
            ptr::null_mut(),
            &mut value_size,
        );
        if value_size != 0 {
            let mut bytes = vec![0u8; value_size as usize];
            let hr = find_value(
                session.0,
                key.as_ptr().cast(),
                key.len() as u32,
                bytes.as_mut_ptr().cast(),
                &mut value_size,
            );
            accepted(hr, "ID3D12ShaderCacheSession::FindValue");
        }

        type SetDeleteOnDestroy = unsafe extern "system" fn(*mut c_void);
        let delete_on_destroy: SetDeleteOnDestroy = vtable(session.0, 10);
        delete_on_destroy(session.0);

        type GetDesc = unsafe extern "system" fn(
            *mut c_void,
            *mut ShaderCacheSessionDesc,
        ) -> *mut ShaderCacheSessionDesc;
        let get_desc: GetDesc = vtable(session.0, 11);
        let mut returned_desc = ShaderCacheSessionDesc {
            identifier: guid(0, 0, 0, [0; 8]),
            mode: 0,
            flags: 0,
            maximum_in_memory_cache_size_bytes: 0,
            maximum_in_memory_cache_entries: 0,
            maximum_value_file_size_bytes: 0,
            version: 0,
        };
        let returned = get_desc(session.0, &mut returned_desc);
        assert_eq!(returned, &raw mut returned_desc);
    }
}
