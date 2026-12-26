//! Native Direct3D 11 device/swap-chain creation and shader-tracing API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{
    Com, Module, blob_pointer, blob_size, buffer_desc, compile, create_buffer,
    create_device_type_flags, resolve, vtable, wide,
};
use winapi::ctypes::c_void;
use winapi::shared::dxgi::{DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_DISCARD, IDXGISwapChain};
use winapi::shared::dxgiformat::DXGI_FORMAT_B8G8R8A8_UNORM;
use winapi::shared::dxgitype::{
    DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC, DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;
use winapi::um::d3dcommon::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_REFERENCE, D3D_DRIVER_TYPE_WARP,
};

const IID_ID3D11_SHADER_TRACE_FACTORY: GUID = GUID {
    Data1: 0x1fbad429,
    Data2: 0x66ab,
    Data3: 0x41cc,
    Data4: [0x96, 0x17, 0x66, 0x7a, 0xc1, 0x0e, 0x44, 0x59],
};
const D3D11_COMPUTE_SHADER_TYPE: u32 = 6;
const D3D11_SHADER_TRACE_FLAG_RECORD_REGISTER_WRITES: u32 = 1;
const D3D11_SHADER_TRACE_FLAG_RECORD_REGISTER_READS: u32 = 2;
const D3D11_TRACE_INPUT_THREAD_ID_REGISTER: u32 = 25;

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: *mut c_void,
        menu: *mut c_void,
        instance: *mut c_void,
        param: *mut c_void,
    ) -> *mut c_void;
    fn DestroyWindow(window: *mut c_void) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

struct Window(*mut c_void);

impl Window {
    fn new() -> Option<Self> {
        let class = wide("STATIC");
        let title = wide("kikizake d3d11 native trace test");
        let instance = unsafe { GetModuleHandleW(ptr::null()) };
        let window = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                0x10000000, // WS_OVERLAPPED; the window starts invisible.
                0,
                0,
                64,
                64,
                ptr::null_mut(),
                ptr::null_mut(),
                instance,
                ptr::null_mut(),
            )
        };
        (!window.is_null()).then_some(Self(window))
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.0);
        }
    }
}

type CreateDeviceAndSwapChain = unsafe extern "system" fn(
    *mut c_void,
    i32,
    *mut c_void,
    u32,
    *const u32,
    u32,
    u32,
    *const DXGI_SWAP_CHAIN_DESC,
    *mut *mut IDXGISwapChain,
    *mut *mut ID3D11Device,
    *mut u32,
    *mut *mut ID3D11DeviceContext,
) -> i32;

#[test]
fn d3d11_create_device_and_swapchain_creates_warp_objects() {
    let Some(d3d11) = Module::load("d3d11.dll") else {
        native::d3d11_util::skip("d3d11.dll is unavailable");
        return;
    };
    let Some(address) = d3d11.proc(b"D3D11CreateDeviceAndSwapChain\0") else {
        native::d3d11_util::skip("D3D11CreateDeviceAndSwapChain is unavailable");
        return;
    };
    let Some(window) = Window::new() else {
        native::d3d11_util::skip("test window creation failed");
        return;
    };
    let create: CreateDeviceAndSwapChain = resolve(address);
    let desc = DXGI_SWAP_CHAIN_DESC {
        BufferDesc: DXGI_MODE_DESC {
            Width: 64,
            Height: 64,
            RefreshRate: DXGI_RATIONAL {
                Numerator: 0,
                Denominator: 0,
            },
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            ScanlineOrdering: 0,
            Scaling: 0,
        },
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 1,
        OutputWindow: window.0.cast(),
        Windowed: 1,
        SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
        Flags: 0,
    };
    let mut swapchain = Com::<IDXGISwapChain>::null();
    let mut device = Com::<ID3D11Device>::null();
    let mut context = Com::<ID3D11DeviceContext>::null();
    let mut feature_level = 0;
    let hr = unsafe {
        create(
            ptr::null_mut(),
            D3D_DRIVER_TYPE_WARP as i32,
            ptr::null_mut(),
            0,
            ptr::null(),
            0,
            D3D11_SDK_VERSION,
            &desc,
            swapchain.as_mut_ptr(),
            device.as_mut_ptr(),
            &mut feature_level,
            context.as_mut_ptr(),
        )
    };
    assert_eq!(hr, S_OK, "D3D11CreateDeviceAndSwapChain failed: {hr:#010x}");
    assert!(!swapchain.is_null());
    assert!(!device.is_null());
    assert!(!context.is_null());
    assert_ne!(feature_level, 0);
}

#[repr(C)]
struct ShaderTraceDesc {
    shader_type: u32,
    flags: u32,
    payload: [u8; 32],
}

#[repr(C, align(8))]
struct TraceStatsBytes([u8; 10240]);

#[repr(C)]
struct TraceStep {
    id: u32,
    instruction_active: i32,
    num_registers_written: u8,
    num_registers_read: u8,
    misc_operations: u16,
    opcode_type: u32,
    current_global_cycle: u64,
}

#[repr(C)]
struct TraceRegister {
    reg_type: u32,
    index: u32,
    operand_index: u8,
    flags: u8,
    padding: [u8; 2],
}

#[repr(C)]
struct TraceValue {
    bits: [u32; 4],
    valid_mask: u8,
    padding: [u8; 3],
}

const COMPUTE_TRACE_SOURCE: &str = r#"
RWStructuredBuffer<uint> output;
[numthreads(1,1,1)]
void main(uint3 tid : SV_DispatchThreadID) {
    output[0] = tid.x + 1;
}
"#;

fn trace_device() -> Option<(Com<ID3D11Device>, Com<ID3D11DeviceContext>)> {
    // Shader tracing is implemented by the reference device and normally needs the
    // optional SDK-layers component for D3D11_CREATE_DEVICE_DEBUGGABLE. Try the
    // documented combinations in order; machines without that optional component skip.
    for driver_type in [
        D3D_DRIVER_TYPE_REFERENCE as i32,
        D3D_DRIVER_TYPE_WARP as i32,
        D3D_DRIVER_TYPE_HARDWARE as i32,
    ] {
        for flags in [D3D11_CREATE_DEVICE_DEBUGGABLE, 0] {
            if let Some(pair) = create_device_type_flags(driver_type, flags) {
                return Some(pair);
            }
        }
    }
    None
}

#[test]
fn d3d11_disassemble11trace_rejects_null_inputs_without_crashing() {
    let Some(compiler) =
        Module::load("d3dcompiler_47.dll").or_else(|| Module::load("d3dcompiler_43.dll"))
    else {
        native::d3d11_util::skip("the shader compiler is unavailable");
        return;
    };
    let Some(address) = compiler.proc(b"D3DDisassemble11Trace\0") else {
        native::d3d11_util::skip("D3DDisassemble11Trace is unavailable");
        return;
    };
    type Disassemble11Trace = unsafe extern "system" fn(
        *const c_void,
        usize,
        *mut c_void,
        u32,
        u32,
        u32,
        *mut *mut c_void,
    ) -> i32;
    let disassemble: Disassemble11Trace = resolve(address);
    let mut disassembly = Com::<c_void>::null();
    let hr = unsafe {
        disassemble(
            ptr::null(),
            0,
            ptr::null_mut(),
            0,
            1,
            0,
            disassembly.as_mut_ptr(),
        )
    };
    assert!(hr < 0, "null inputs unexpectedly succeeded: {hr:#010x}");
    assert!(disassembly.is_null());
}

#[test]
fn d3d11_shader_trace_factory_trace_methods_and_disassembly_when_supported() {
    let Some((device, context)) = trace_device() else {
        native::d3d11_util::skip("no Direct3D device is available");
        return;
    };
    let Some(factory) = (unsafe { device.query_guid(&IID_ID3D11_SHADER_TRACE_FACTORY) }) else {
        native::d3d11_util::skip(
            "shader tracing is unavailable without the reference/SDK-layers device",
        );
        return;
    };
    let Some(blob) = compile(COMPUTE_TRACE_SOURCE, b"main\0", b"cs_5_0\0") else {
        native::d3d11_util::skip("compute shader compilation is unavailable");
        return;
    };
    unsafe {
        let mut shader = Com::<ID3D11ComputeShader>::null();
        let shader_hr = (*device.0).CreateComputeShader(
            blob_pointer(blob.0),
            blob_size(blob.0),
            ptr::null_mut(),
            shader.as_mut_ptr(),
        );
        if shader_hr != S_OK || shader.is_null() {
            native::d3d11_util::skip("compute shader creation failed");
            return;
        }

        type CreateShaderTrace = unsafe extern "system" fn(
            *mut c_void,
            *mut c_void,
            *const ShaderTraceDesc,
            *mut *mut c_void,
        ) -> i32;
        let create_trace: CreateShaderTrace = vtable(factory.0, 3);
        let mut trace_desc: ShaderTraceDesc = zeroed();
        trace_desc.shader_type = D3D11_COMPUTE_SHADER_TYPE;
        trace_desc.flags = D3D11_SHADER_TRACE_FLAG_RECORD_REGISTER_WRITES
            | D3D11_SHADER_TRACE_FLAG_RECORD_REGISTER_READS;
        let mut trace = Com::<c_void>::null();
        let trace_hr = create_trace(factory.0, shader.cast(), &trace_desc, trace.as_mut_ptr());
        if trace_hr != S_OK || trace.is_null() {
            native::d3d11_util::skip("the reference shader-tracing implementation is unavailable");
            return;
        }

        let mut desc = buffer_desc(4, D3D11_BIND_UNORDERED_ACCESS);
        desc.MiscFlags = D3D11_RESOURCE_MISC_BUFFER_STRUCTURED;
        desc.StructureByteStride = 4;
        let Some(buffer) = create_buffer(device.0, &desc) else {
            native::d3d11_util::skip("trace output buffer creation failed");
            return;
        };
        let mut uav_desc: D3D11_UNORDERED_ACCESS_VIEW_DESC = zeroed();
        uav_desc.Format = 0; // DXGI_FORMAT_UNKNOWN for structured buffers.
        uav_desc.ViewDimension = D3D11_UAV_DIMENSION_BUFFER;
        uav_desc.u.Buffer_mut().NumElements = 1;
        let mut uav = Com::<ID3D11UnorderedAccessView>::null();
        let uav_hr =
            (*device.0).CreateUnorderedAccessView(buffer.cast(), &uav_desc, uav.as_mut_ptr());
        if uav_hr != S_OK || uav.is_null() {
            native::d3d11_util::skip("trace output UAV creation failed");
            return;
        }
        let uavs = [uav.0];
        (*context.0).CSSetShader(shader.0, ptr::null(), 0);
        (*context.0).CSSetUnorderedAccessViews(0, 1, uavs.as_ptr(), ptr::null());
        (*context.0).Dispatch(1, 1, 1);
        (*context.0).Flush();

        type TraceReady = unsafe extern "system" fn(*mut c_void, *mut u64) -> i32;
        type ResetTrace = unsafe extern "system" fn(*mut c_void);
        type GetTraceStats = unsafe extern "system" fn(*mut c_void, *mut c_void) -> i32;
        type PSSelectStamp = unsafe extern "system" fn(*mut c_void, u32) -> i32;
        type GetInitialRegisterContents =
            unsafe extern "system" fn(*mut c_void, *mut TraceRegister, *mut TraceValue) -> i32;
        type GetStep = unsafe extern "system" fn(*mut c_void, u32, *mut TraceStep) -> i32;
        type GetRegister = unsafe extern "system" fn(
            *mut c_void,
            u32,
            u32,
            *mut TraceRegister,
            *mut TraceValue,
        ) -> i32;
        let trace_ready: TraceReady = vtable(trace.0, 3);
        let reset_trace: ResetTrace = vtable(trace.0, 4);
        let get_trace_stats: GetTraceStats = vtable(trace.0, 5);
        let ps_select_stamp: PSSelectStamp = vtable(trace.0, 6);
        let initial_register: GetInitialRegisterContents = vtable(trace.0, 7);
        let get_step: GetStep = vtable(trace.0, 8);
        let written_register: GetRegister = vtable(trace.0, 9);
        let read_register: GetRegister = vtable(trace.0, 10);

        let mut invocation_count = 0;
        let ready_hr = trace_ready(trace.0, &mut invocation_count);
        let mut stats = TraceStatsBytes([0; 10240]);
        let stats_hr = get_trace_stats(trace.0, stats.0.as_mut_ptr().cast());
        let trace_steps = u32::from_ne_bytes(stats.0[44..48].try_into().unwrap_or([0; 4]));
        let _stamp_hr = ps_select_stamp(trace.0, 0);
        let mut register = TraceRegister {
            reg_type: D3D11_TRACE_INPUT_THREAD_ID_REGISTER,
            index: 0,
            operand_index: 0,
            flags: 0,
            padding: [0; 2],
        };
        let mut value: TraceValue = zeroed();
        let _initial_hr = initial_register(trace.0, &mut register, &mut value);
        if ready_hr == S_OK && stats_hr == S_OK && trace_steps != 0 {
            let mut step: TraceStep = zeroed();
            let _step_hr = get_step(trace.0, 0, &mut step);
            let mut access_register: TraceRegister = zeroed();
            let mut access_value: TraceValue = zeroed();
            let _written_hr =
                written_register(trace.0, 0, 0, &mut access_register, &mut access_value);
            let _read_hr = read_register(trace.0, 0, 0, &mut access_register, &mut access_value);
        } else {
            // Execute the accessors once even on a not-yet-ready trace. The reference
            // implementation returns a controlled failure rather than crashing.
            let mut step: TraceStep = zeroed();
            let _step_hr = get_step(trace.0, 0, &mut step);
            let mut access_register: TraceRegister = zeroed();
            let mut access_value: TraceValue = zeroed();
            let _written_hr =
                written_register(trace.0, 0, 0, &mut access_register, &mut access_value);
            let _read_hr = read_register(trace.0, 0, 0, &mut access_register, &mut access_value);
        }

        if let Some(compiler) =
            Module::load("d3dcompiler_47.dll").or_else(|| Module::load("d3dcompiler_43.dll"))
        {
            if let Some(address) = compiler.proc(b"D3DDisassemble11Trace\0") {
                type Disassemble11Trace = unsafe extern "system" fn(
                    *const c_void,
                    usize,
                    *mut c_void,
                    u32,
                    u32,
                    u32,
                    *mut *mut c_void,
                ) -> i32;
                let disassemble: Disassemble11Trace = resolve(address);
                let mut disassembly = Com::<c_void>::null();
                let _disassembly_hr = disassemble(
                    blob_pointer(blob.0),
                    blob_size(blob.0),
                    trace.0,
                    0,
                    trace_steps.max(1),
                    0,
                    disassembly.as_mut_ptr(),
                );
            }
        }
        reset_trace(trace.0);
    }
}
