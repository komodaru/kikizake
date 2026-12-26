//! Native D3DX11 scan, segmented-scan, and FFT API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{Com, Module, buffer_desc, create_buffer, create_device, resolve, vtable};
use winapi::ctypes::c_void;
use winapi::shared::dxgiformat::{
    DXGI_FORMAT_R32_SINT, DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32_UINT,
};
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;

const D3DX11_SCAN_DATA_TYPE_INT: u32 = 2;
const D3DX11_SCAN_OPCODE_ADD: u32 = 1;
const D3DX11_SCAN_DIRECTION_FORWARD: u32 = 1;
const D3DX11_SCAN_DIRECTION_BACKWARD: u32 = 2;
const D3DX11_FFT_DATA_TYPE_COMPLEX: u32 = 1;
const D3DX11_FFT_DIM_MASK_1D: u32 = 1;
const D3DX11_FFT_CREATE_FLAG_NO_PRECOMPUTE_BUFFERS: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
struct FftDesc {
    num_dimensions: u32,
    element_lengths: [u32; 32],
    dimension_mask: u32,
    data_type: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct FftBufferInfo {
    num_temp_buffer_sizes: u32,
    temp_buffer_float_sizes: [u32; 4],
    num_precompute_buffer_sizes: u32,
    precompute_buffer_float_sizes: [u32; 4],
}

type CreateScan =
    unsafe extern "system" fn(*mut ID3D11DeviceContext, u32, u32, *mut *mut c_void) -> i32;
type CreateSegmentedScan =
    unsafe extern "system" fn(*mut ID3D11DeviceContext, u32, *mut *mut c_void) -> i32;
type CreateFft = unsafe extern "system" fn(
    *mut ID3D11DeviceContext,
    *const FftDesc,
    u32,
    *mut FftBufferInfo,
    *mut *mut c_void,
) -> i32;
type CreateFft1 = unsafe extern "system" fn(
    *mut ID3D11DeviceContext,
    u32,
    u32,
    *mut FftBufferInfo,
    *mut *mut c_void,
) -> i32;
type CreateFft2 = unsafe extern "system" fn(
    *mut ID3D11DeviceContext,
    u32,
    u32,
    u32,
    *mut FftBufferInfo,
    *mut *mut c_void,
) -> i32;
type CreateFft3 = unsafe extern "system" fn(
    *mut ID3D11DeviceContext,
    u32,
    u32,
    u32,
    u32,
    *mut FftBufferInfo,
    *mut *mut c_void,
) -> i32;

fn d3dcsx() -> Option<Module> {
    Module::load("d3dcsx_47.dll")
        .or_else(|| Module::load("d3dcsx_43.dll"))
        .or_else(|| Module::load("d3dcsx_42.dll"))
}

fn buffer_with_data(
    device: *mut ID3D11Device,
    bytes: &[u8],
    bind: u32,
    misc: u32,
) -> Option<Com<ID3D11Buffer>> {
    let mut desc = buffer_desc(bytes.len() as u32, bind);
    desc.MiscFlags = misc;
    let data = D3D11_SUBRESOURCE_DATA {
        pSysMem: bytes.as_ptr().cast(),
        SysMemPitch: 0,
        SysMemSlicePitch: 0,
    };
    let mut buffer = Com::null();
    let hr = unsafe { (*device).CreateBuffer(&desc, &data, buffer.as_mut_ptr()) };
    (hr == S_OK && !buffer.is_null()).then_some(buffer)
}

fn typed_uav(
    device: *mut ID3D11Device,
    buffer: *mut ID3D11Buffer,
    elements: u32,
    format: u32,
) -> Option<Com<ID3D11UnorderedAccessView>> {
    let mut desc: D3D11_UNORDERED_ACCESS_VIEW_DESC = unsafe { zeroed() };
    desc.Format = format;
    desc.ViewDimension = D3D11_UAV_DIMENSION_BUFFER;
    unsafe {
        let view = desc.u.Buffer_mut();
        view.FirstElement = 0;
        view.NumElements = elements;
        view.Flags = 0;
    }
    let mut uav = Com::null();
    let hr = unsafe { (*device).CreateUnorderedAccessView(buffer.cast(), &desc, uav.as_mut_ptr()) };
    (hr == S_OK && !uav.is_null()).then_some(uav)
}

fn raw_uav(
    device: *mut ID3D11Device,
    buffer: *mut ID3D11Buffer,
    floats: u32,
) -> Option<Com<ID3D11UnorderedAccessView>> {
    let mut desc: D3D11_UNORDERED_ACCESS_VIEW_DESC = unsafe { zeroed() };
    desc.Format = DXGI_FORMAT_R32_TYPELESS;
    desc.ViewDimension = D3D11_UAV_DIMENSION_BUFFER;
    unsafe {
        let view = desc.u.Buffer_mut();
        view.FirstElement = 0;
        view.NumElements = floats;
        view.Flags = D3D11_BUFFER_UAV_FLAG_RAW;
    }
    let mut uav = Com::null();
    let hr = unsafe { (*device).CreateUnorderedAccessView(buffer.cast(), &desc, uav.as_mut_ptr()) };
    (hr == S_OK && !uav.is_null()).then_some(uav)
}

fn scan_buffers(
    device: *mut ID3D11Device,
    elements: u32,
) -> Option<(
    Com<ID3D11UnorderedAccessView>,
    Com<ID3D11UnorderedAccessView>,
)> {
    let input_values = vec![1u32; elements as usize];
    let input_bytes = input_values.len() * 4;
    let input = buffer_with_data(
        device,
        unsafe { std::slice::from_raw_parts(input_values.as_ptr().cast::<u8>(), input_bytes) },
        D3D11_BIND_UNORDERED_ACCESS,
        0,
    )?;
    let output = create_buffer(
        device,
        &buffer_desc(elements * 4, D3D11_BIND_UNORDERED_ACCESS),
    )?;
    Some((
        typed_uav(device, input.0, elements, DXGI_FORMAT_R32_SINT)?,
        typed_uav(device, output.0, elements, DXGI_FORMAT_R32_SINT)?,
    ))
}

#[test]
fn d3dx11_scan_and_segmented_scan_execute_on_warp() {
    let Some((device, context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    let Some(dll) = d3dcsx() else {
        native::d3d11_util::skip("D3DCSX is unavailable");
        return;
    };
    let Some((scan_uav, scan_dst_uav)) = scan_buffers(device.0, 8) else {
        native::d3d11_util::skip("scan UAV creation is unavailable");
        return;
    };

    unsafe {
        if let Some(address) = dll.proc(b"D3DX11CreateScan\0") {
            let create_scan: CreateScan = resolve(address);
            let mut scan = Com::<c_void>::null();
            let hr = create_scan(context.0, 8, 2, scan.as_mut_ptr());
            if hr == S_OK && !scan.is_null() {
                type SetDirection = unsafe extern "system" fn(*mut c_void, u32) -> i32;
                type Scan = unsafe extern "system" fn(
                    *mut c_void,
                    u32,
                    u32,
                    u32,
                    *mut ID3D11UnorderedAccessView,
                    *mut ID3D11UnorderedAccessView,
                ) -> i32;
                type Multiscan = unsafe extern "system" fn(
                    *mut c_void,
                    u32,
                    u32,
                    u32,
                    u32,
                    u32,
                    *mut ID3D11UnorderedAccessView,
                    *mut ID3D11UnorderedAccessView,
                ) -> i32;
                let set_direction: SetDirection = vtable(scan.0, 3);
                let scan_method: Scan = vtable(scan.0, 4);
                let multiscan: Multiscan = vtable(scan.0, 5);
                assert_eq!(set_direction(scan.0, D3DX11_SCAN_DIRECTION_BACKWARD), S_OK);
                assert_eq!(set_direction(scan.0, D3DX11_SCAN_DIRECTION_FORWARD), S_OK);
                let scan_hr = scan_method(
                    scan.0,
                    D3DX11_SCAN_DATA_TYPE_INT,
                    D3DX11_SCAN_OPCODE_ADD,
                    8,
                    scan_uav.0,
                    scan_dst_uav.0,
                );
                let multiscan_hr = multiscan(
                    scan.0,
                    D3DX11_SCAN_DATA_TYPE_INT,
                    D3DX11_SCAN_OPCODE_ADD,
                    4,
                    4,
                    2,
                    scan_uav.0,
                    scan_dst_uav.0,
                );
                assert_eq!(scan_hr, S_OK);
                assert_eq!(multiscan_hr, S_OK);
            }
        }

        if let Some(address) = dll.proc(b"D3DX11CreateSegmentedScan\0") {
            let create_segmented: CreateSegmentedScan = resolve(address);
            let mut segmented = Com::<c_void>::null();
            let hr = create_segmented(context.0, 8, segmented.as_mut_ptr());
            if hr == S_OK && !segmented.is_null() {
                let flags = [1u32];
                if let Some(flags_buffer) = buffer_with_data(
                    device.0,
                    std::slice::from_raw_parts(flags.as_ptr().cast::<u8>(), 4),
                    D3D11_BIND_UNORDERED_ACCESS,
                    0,
                ) {
                    if let Some(flags_uav) =
                        typed_uav(device.0, flags_buffer.0, 1, DXGI_FORMAT_R32_UINT)
                    {
                        type SetDirection = unsafe extern "system" fn(*mut c_void, u32) -> i32;
                        type SegScan = unsafe extern "system" fn(
                            *mut c_void,
                            u32,
                            u32,
                            u32,
                            *mut ID3D11UnorderedAccessView,
                            *mut ID3D11UnorderedAccessView,
                            *mut ID3D11UnorderedAccessView,
                        ) -> i32;
                        let set_direction: SetDirection = vtable(segmented.0, 3);
                        let seg_scan: SegScan = vtable(segmented.0, 4);
                        assert_eq!(
                            set_direction(segmented.0, D3DX11_SCAN_DIRECTION_BACKWARD),
                            S_OK
                        );
                        assert_eq!(
                            set_direction(segmented.0, D3DX11_SCAN_DIRECTION_FORWARD),
                            S_OK
                        );
                        let seg_scan_hr = seg_scan(
                            segmented.0,
                            D3DX11_SCAN_DATA_TYPE_INT,
                            D3DX11_SCAN_OPCODE_ADD,
                            8,
                            scan_uav.0,
                            flags_uav.0,
                            scan_dst_uav.0,
                        );
                        assert_eq!(seg_scan_hr, S_OK);
                    }
                }
            }
        }
        (*context.0).Flush();
    }
}

fn create_raw_buffer(
    device: *mut ID3D11Device,
    floats: u32,
    initial: Option<&[f32]>,
) -> Option<(Com<ID3D11Buffer>, Com<ID3D11UnorderedAccessView>)> {
    let bytes_len = (floats.max(1) * 4) as usize;
    let mut desc = buffer_desc(floats.max(1) * 4, D3D11_BIND_UNORDERED_ACCESS);
    desc.MiscFlags = D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS;
    let data;
    let data_ptr = if let Some(values) = initial {
        assert!(values.len() * 4 <= bytes_len);
        data = D3D11_SUBRESOURCE_DATA {
            pSysMem: values.as_ptr().cast(),
            SysMemPitch: 0,
            SysMemSlicePitch: 0,
        };
        &data
    } else {
        ptr::null()
    };
    let mut buffer = Com::null();
    let hr = unsafe { (*device).CreateBuffer(&desc, data_ptr, buffer.as_mut_ptr()) };
    if hr != S_OK || buffer.is_null() {
        return None;
    }
    let uav = raw_uav(device, buffer.0, floats.max(1))?;
    Some((buffer, uav))
}

#[test]
fn d3dx11_fft_creation_variants_scales_attach_and_transforms() {
    let Some((device, context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    let Some(dll) = d3dcsx() else {
        native::d3d11_util::skip("D3DCSX is unavailable");
        return;
    };
    unsafe {
        let mut created = Vec::<Com<c_void>>::new();
        if let Some(address) = dll.proc(b"D3DX11CreateFFT\0") {
            let create: CreateFft = resolve(address);
            let mut desc: FftDesc = zeroed();
            desc.num_dimensions = 1;
            desc.element_lengths[0] = 4;
            desc.dimension_mask = D3DX11_FFT_DIM_MASK_1D;
            desc.data_type = D3DX11_FFT_DATA_TYPE_COMPLEX;
            let mut info: FftBufferInfo = zeroed();
            let mut fft = Com::<c_void>::null();
            let _hr = create(
                context.0,
                &desc,
                D3DX11_FFT_CREATE_FLAG_NO_PRECOMPUTE_BUFFERS,
                &mut info,
                fft.as_mut_ptr(),
            );
            if !fft.is_null() {
                created.push(fft);
            }
        }

        for (export, dimensions) in [
            (&b"D3DX11CreateFFT1DReal\0"[..], 1),
            (&b"D3DX11CreateFFT1DComplex\0"[..], 1),
            (&b"D3DX11CreateFFT2DReal\0"[..], 2),
            (&b"D3DX11CreateFFT2DComplex\0"[..], 2),
            (&b"D3DX11CreateFFT3DReal\0"[..], 3),
            (&b"D3DX11CreateFFT3DComplex\0"[..], 3),
        ] {
            let Some(address) = dll.proc(export) else {
                continue;
            };
            let mut info: FftBufferInfo = zeroed();
            let mut fft = Com::<c_void>::null();
            match dimensions {
                1 => {
                    let create: CreateFft1 = resolve(address);
                    let _hr = create(
                        context.0,
                        4,
                        D3DX11_FFT_CREATE_FLAG_NO_PRECOMPUTE_BUFFERS,
                        &mut info,
                        fft.as_mut_ptr(),
                    );
                }
                2 => {
                    let create: CreateFft2 = resolve(address);
                    let _hr = create(
                        context.0,
                        2,
                        2,
                        D3DX11_FFT_CREATE_FLAG_NO_PRECOMPUTE_BUFFERS,
                        &mut info,
                        fft.as_mut_ptr(),
                    );
                }
                _ => {
                    let create: CreateFft3 = resolve(address);
                    let _hr = create(
                        context.0,
                        2,
                        2,
                        2,
                        D3DX11_FFT_CREATE_FLAG_NO_PRECOMPUTE_BUFFERS,
                        &mut info,
                        fft.as_mut_ptr(),
                    );
                }
            }
            if !fft.is_null() {
                created.push(fft);
            }
        }

        let Some(address) = dll.proc(b"D3DX11CreateFFT1DComplex\0") else {
            native::d3d11_util::skip("D3DX11CreateFFT1DComplex is unavailable");
            return;
        };
        let create: CreateFft1 = resolve(address);
        let mut info: FftBufferInfo = zeroed();
        let mut fft = Com::<c_void>::null();
        let create_hr = create(context.0, 7, 0, &mut info, fft.as_mut_ptr());
        if create_hr != S_OK || fft.is_null() {
            native::d3d11_util::skip("D3DX11 FFT object creation failed on this device");
            return;
        }

        type SetScale = unsafe extern "system" fn(*mut c_void, f32) -> i32;
        type GetScale = unsafe extern "system" fn(*mut c_void) -> f32;
        type Attach = unsafe extern "system" fn(
            *mut c_void,
            u32,
            *const *mut ID3D11UnorderedAccessView,
            u32,
            *const *mut ID3D11UnorderedAccessView,
        ) -> i32;
        type Transform = unsafe extern "system" fn(
            *mut c_void,
            *mut ID3D11UnorderedAccessView,
            *mut *mut ID3D11UnorderedAccessView,
        ) -> i32;
        let set_forward: SetScale = vtable(fft.0, 3);
        let get_forward: GetScale = vtable(fft.0, 4);
        let set_inverse: SetScale = vtable(fft.0, 5);
        let get_inverse: GetScale = vtable(fft.0, 6);
        let attach: Attach = vtable(fft.0, 7);
        let forward: Transform = vtable(fft.0, 8);
        let inverse: Transform = vtable(fft.0, 9);

        let _forward_scale_hr = set_forward(fft.0, 2.0);
        assert_eq!(get_forward(fft.0), 2.0);
        let _inverse_scale_hr = set_inverse(fft.0, 0.5);
        assert_eq!(get_inverse(fft.0), 0.5);

        let mut temp_memory = Vec::new();
        let mut temp_uavs = Vec::new();
        for index in 0..info.num_temp_buffer_sizes.min(4) as usize {
            if let Some(pair) =
                create_raw_buffer(device.0, info.temp_buffer_float_sizes[index].max(8), None)
            {
                temp_uavs.push(pair.1.0);
                temp_memory.push(pair);
            }
        }
        let mut precompute_memory = Vec::new();
        let mut precompute_uavs = Vec::new();
        for index in 0..info.num_precompute_buffer_sizes.min(4) as usize {
            if let Some(pair) = create_raw_buffer(
                device.0,
                info.precompute_buffer_float_sizes[index].max(8),
                None,
            ) {
                precompute_uavs.push(pair.1.0);
                precompute_memory.push(pair);
            }
        }
        assert!(info.num_temp_buffer_sizes >= 1);
        assert!(info.num_precompute_buffer_sizes >= 1);
        let input_values = [1.0f32; 14];
        let Some((_input_buffer, input_uav)) = create_raw_buffer(device.0, 14, Some(&input_values))
        else {
            native::d3d11_util::skip("FFT input UAV creation is unavailable");
            return;
        };
        let Some((_output_buffer, output_uav)) = create_raw_buffer(device.0, 14, None) else {
            native::d3d11_util::skip("FFT output UAV creation is unavailable");
            return;
        };
        let attach_hr = attach(
            fft.0,
            temp_uavs.len() as u32,
            temp_uavs.as_ptr(),
            precompute_uavs.len() as u32,
            precompute_uavs.as_ptr(),
        );
        let mut forward_output = output_uav.0;
        let forward_hr = forward(fft.0, input_uav.0, &mut forward_output);
        assert_eq!(forward_hr, S_OK);
        assert!(!forward_output.is_null());
        let inverse_input = forward_output;
        let mut inverse_output = output_uav.0;
        let inverse_hr = inverse(fft.0, inverse_input, &mut inverse_output);
        assert_eq!(inverse_hr, S_OK);
        assert_eq!(attach_hr, S_OK);
        (*context.0).Flush();
        drop(created);
    }
}
