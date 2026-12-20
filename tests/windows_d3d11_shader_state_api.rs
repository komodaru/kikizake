//! D3D11 shader-stage state get/set behavior on a WARP immediate context.
//!
//! D3D11 is loaded dynamically so systems without the optional runtime can
//! skip this integration test. No window or shader compiler is needed.

#![cfg(windows)]

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8]) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: this module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle was returned by LoadLibraryA and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

#[repr(transparent)]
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

    fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is an owned COM interface pointer; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

const D3D_DRIVER_TYPE_WARP: i32 = 5;
const D3D11_SDK_VERSION: u32 = 7;

// D3D11CreateDevice and the ID3D11DeviceContext shader state methods follow
// the signatures in d3d11.h. Opaque pointers represent the COM interfaces.
type D3d11CreateDevice = unsafe extern "system" fn(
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
) -> i32;
type VsSetShader = unsafe extern "system" fn(*mut c_void, *mut c_void, *const *mut c_void, u32);
type VsGetShader =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut *mut c_void, *mut u32);
type PsSetShader = unsafe extern "system" fn(*mut c_void, *mut c_void, *const *mut c_void, u32);
type PsGetShader =
    unsafe extern "system" fn(*mut c_void, *mut *mut c_void, *mut *mut c_void, *mut u32);
type StageSetShader = VsSetShader;
type StageGetShader = VsGetShader;
type SetContextObjectArray = unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void);
type GetContextObjectArray = unsafe extern "system" fn(*mut c_void, u32, u32, *mut *mut c_void);

#[test]
fn d3d11_warp_shader_stage_set_get_null_state() {
    let Some(d3d11) = Module::load(b"d3d11.dll\0") else {
        eprintln!("skipped: optional D3D11 runtime is unavailable");
        return;
    };
    let Some(create_device) = d3d11.proc(b"D3D11CreateDevice\0") else {
        eprintln!("skipped: D3D11CreateDevice entrypoint is unavailable");
        return;
    };
    // SAFETY: this export has the D3D11CreateDevice signature declared in d3d11.h.
    let create_device: D3d11CreateDevice = unsafe { transmute(create_device) };

    let mut device = ComPtr::null();
    let mut context = ComPtr::null();
    let mut feature_level = 0;
    // SAFETY: arguments match D3D11CreateDevice; a null adapter and WARP
    // driver type request a software-rendered device and immediate context.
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
        !device.is_null(),
        "D3D11CreateDevice returned a null device"
    );
    assert!(
        !context.is_null(),
        "D3D11CreateDevice returned a null immediate context"
    );
    assert_ne!(
        feature_level, 0,
        "D3D11CreateDevice returned no feature level"
    );

    let context_vtable = unsafe { *(context.as_ptr() as *mut *const *const c_void) };
    // ID3D11DeviceContext's d3d11.h vtable has PSSetShader at slot 9,
    // VSSetShader at slot 11, PSGetShader at slot 74, and VSGetShader at
    // slot 76. The Set methods accept a class-instance pointer array and count;
    // the Get methods return that array and an in/out UINT element count.
    let ps_set_shader: PsSetShader = unsafe { transmute(*context_vtable.add(9)) };
    let ps_get_shader: PsGetShader = unsafe { transmute(*context_vtable.add(74)) };
    let vs_set_shader: VsSetShader = unsafe { transmute(*context_vtable.add(11)) };
    let vs_get_shader: VsGetShader = unsafe { transmute(*context_vtable.add(76)) };

    // Passing a null shader, null class-instance array, and count zero clears
    // the vertex-shader binding without requiring compiled shader bytecode.
    // SAFETY: `context` is live and all null arguments/count match VSSetShader.
    unsafe {
        vs_set_shader(context.as_ptr(), ptr::null_mut(), ptr::null(), 0);
    }

    let mut shader = ComPtr::null();
    // VSGetShader's pNumClassInstances is in/out: initialize it to the
    // capacity of ppClassInstances (one), then check the actual returned count.
    // ComPtr's transparent representation makes this one-element output array
    // ABI-compatible, and also releases an unexpected non-null COM result.
    let mut class_instances = [ComPtr::null()];
    let mut class_instance_count = class_instances.len() as u32;
    // SAFETY: the shader output, one-element class-instance array, and count
    // pointer are writable and valid for VSGetShader's declared signature.
    unsafe {
        vs_get_shader(
            context.as_ptr(),
            shader.as_mut_ptr(),
            class_instances.as_mut_ptr().cast::<*mut c_void>(),
            &mut class_instance_count,
        );
    }
    assert!(
        shader.is_null(),
        "VSGetShader returned a shader after VSSetShader(NULL, NULL, 0)"
    );
    assert_eq!(
        class_instance_count, 0,
        "VSGetShader did not report zero class instances"
    );
    assert!(
        class_instances[0].is_null(),
        "VSGetShader returned a class instance after clearing the vertex shader"
    );

    // SAFETY: `context` is live and all null arguments/count match PSSetShader.
    unsafe {
        ps_set_shader(context.as_ptr(), ptr::null_mut(), ptr::null(), 0);
    }

    let mut pixel_shader = ComPtr::null();
    let mut pixel_class_instances = [ComPtr::null()];
    let mut pixel_class_instance_count = pixel_class_instances.len() as u32;
    // SAFETY: the shader output, one-element class-instance array, and count
    // pointer are writable and valid for PSGetShader's d3d11.h signature.
    unsafe {
        ps_get_shader(
            context.as_ptr(),
            pixel_shader.as_mut_ptr(),
            pixel_class_instances.as_mut_ptr().cast::<*mut c_void>(),
            &mut pixel_class_instance_count,
        );
    }
    assert!(
        pixel_shader.is_null(),
        "PSGetShader returned a shader after PSSetShader(NULL, NULL, 0)"
    );
    assert_eq!(
        pixel_class_instance_count, 0,
        "PSGetShader did not report zero class instances"
    );
    assert!(
        pixel_class_instances[0].is_null(),
        "PSGetShader returned a class instance after clearing the pixel shader"
    );

    // d3d11.h declares all shader-stage resource setters with
    // (This, UINT StartSlot, UINT Num*, interface *const *) and getters with
    // (This, UINT StartSlot, UINT Num*, interface **). The exact
    // ID3D11DeviceContext vtable slots for the previously covered VS/PS methods
    // and the added GS/HS/DS/CS methods are listed below.
    let vs_set_constant_buffers: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(7)) };
    let ps_set_shader_resources: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(8)) };
    let ps_set_samplers: SetContextObjectArray = unsafe { transmute(*context_vtable.add(10)) };
    let ps_set_constant_buffers: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(16)) };
    let vs_set_shader_resources: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(25)) };
    let vs_set_samplers: SetContextObjectArray = unsafe { transmute(*context_vtable.add(26)) };

    let vs_get_constant_buffers: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(72)) };
    let ps_get_shader_resources: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(73)) };
    let ps_get_samplers: GetContextObjectArray = unsafe { transmute(*context_vtable.add(75)) };
    let ps_get_constant_buffers: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(77)) };
    let vs_get_shader_resources: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(84)) };
    let vs_get_samplers: GetContextObjectArray = unsafe { transmute(*context_vtable.add(85)) };

    // d3d11.h vtable slots, checked against ID3D11DeviceContextVtbl:
    // GS: SetConstantBuffers=22, SetShaderResources=31, SetSamplers=32,
    //     GetConstantBuffers=81, GetShaderResources=87, GetSamplers=88.
    // HS: SetShaderResources=59, SetSamplers=61, SetConstantBuffers=62,
    //     GetShaderResources=97, GetSamplers=99, GetConstantBuffers=100.
    // DS: SetShaderResources=63, SetSamplers=65, SetConstantBuffers=66,
    //     GetShaderResources=101, GetSamplers=103, GetConstantBuffers=104.
    // CS: SetShaderResources=67, SetSamplers=70, SetConstantBuffers=71,
    //     GetShaderResources=105, GetSamplers=108, GetConstantBuffers=109.
    let gs_set_constant_buffers: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(22)) };
    let gs_set_shader_resources: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(31)) };
    let gs_set_samplers: SetContextObjectArray = unsafe { transmute(*context_vtable.add(32)) };
    let gs_get_constant_buffers: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(81)) };
    let gs_get_shader_resources: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(87)) };
    let gs_get_samplers: GetContextObjectArray = unsafe { transmute(*context_vtable.add(88)) };

    let hs_set_shader_resources: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(59)) };
    let hs_set_samplers: SetContextObjectArray = unsafe { transmute(*context_vtable.add(61)) };
    let hs_set_constant_buffers: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(62)) };
    let hs_get_shader_resources: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(97)) };
    let hs_get_samplers: GetContextObjectArray = unsafe { transmute(*context_vtable.add(99)) };
    let hs_get_constant_buffers: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(100)) };

    let ds_set_shader_resources: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(63)) };
    let ds_set_samplers: SetContextObjectArray = unsafe { transmute(*context_vtable.add(65)) };
    let ds_set_constant_buffers: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(66)) };
    let ds_get_shader_resources: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(101)) };
    let ds_get_samplers: GetContextObjectArray = unsafe { transmute(*context_vtable.add(103)) };
    let ds_get_constant_buffers: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(104)) };

    let cs_set_shader_resources: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(67)) };
    let cs_set_samplers: SetContextObjectArray = unsafe { transmute(*context_vtable.add(70)) };
    let cs_set_constant_buffers: SetContextObjectArray =
        unsafe { transmute(*context_vtable.add(71)) };
    let cs_get_shader_resources: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(105)) };
    let cs_get_samplers: GetContextObjectArray = unsafe { transmute(*context_vtable.add(108)) };
    let cs_get_constant_buffers: GetContextObjectArray =
        unsafe { transmute(*context_vtable.add(109)) };

    let null_objects = [ptr::null_mut()];
    for (name, set, get) in [
        (
            "VS constant buffer",
            vs_set_constant_buffers,
            vs_get_constant_buffers,
        ),
        (
            "PS constant buffer",
            ps_set_constant_buffers,
            ps_get_constant_buffers,
        ),
        (
            "VS shader resource",
            vs_set_shader_resources,
            vs_get_shader_resources,
        ),
        (
            "PS shader resource",
            ps_set_shader_resources,
            ps_get_shader_resources,
        ),
        ("VS sampler", vs_set_samplers, vs_get_samplers),
        ("PS sampler", ps_set_samplers, ps_get_samplers),
        (
            "GS constant buffer",
            gs_set_constant_buffers,
            gs_get_constant_buffers,
        ),
        (
            "GS shader resource",
            gs_set_shader_resources,
            gs_get_shader_resources,
        ),
        ("GS sampler", gs_set_samplers, gs_get_samplers),
        (
            "HS constant buffer",
            hs_set_constant_buffers,
            hs_get_constant_buffers,
        ),
        (
            "HS shader resource",
            hs_set_shader_resources,
            hs_get_shader_resources,
        ),
        ("HS sampler", hs_set_samplers, hs_get_samplers),
        (
            "DS constant buffer",
            ds_set_constant_buffers,
            ds_get_constant_buffers,
        ),
        (
            "DS shader resource",
            ds_set_shader_resources,
            ds_get_shader_resources,
        ),
        ("DS sampler", ds_set_samplers, ds_get_samplers),
        (
            "CS constant buffer",
            cs_set_constant_buffers,
            cs_get_constant_buffers,
        ),
        (
            "CS shader resource",
            cs_set_shader_resources,
            cs_get_shader_resources,
        ),
        ("CS sampler", cs_set_samplers, cs_get_samplers),
    ] {
        // SAFETY: `context` is live; StartSlot=0 and Num*=1 address one
        // writable/bindable slot, and the one-element array contains null.
        unsafe {
            set(context.as_ptr(), 0, 1, null_objects.as_ptr());
        }

        let mut returned_object = ComPtr::null();
        // SAFETY: `returned_object` provides one writable interface-pointer
        // slot matching the getter's Num*=1. Its guard releases any ref returned.
        unsafe {
            get(context.as_ptr(), 0, 1, returned_object.as_mut_ptr());
        }
        assert!(
            returned_object.is_null(),
            "{name} getter returned a non-null interface after setting null"
        );
    }

    // d3d11.h declares the same shader/class-instance ABI for every stage:
    // Set(This, shader, ID3D11ClassInstance *const *, UINT), and
    // Get(This, shader**, ID3D11ClassInstance**, UINT*). The exact context
    // vtable slots are GSSet/GetShader=23/82, HSSet/GetShader=60/98,
    // DSSet/GetShader=64/102, and CSSet/GetShader=69/107.
    let gs_set_shader: StageSetShader = unsafe { transmute(*context_vtable.add(23)) };
    let gs_get_shader: StageGetShader = unsafe { transmute(*context_vtable.add(82)) };
    let hs_set_shader: StageSetShader = unsafe { transmute(*context_vtable.add(60)) };
    let hs_get_shader: StageGetShader = unsafe { transmute(*context_vtable.add(98)) };
    let ds_set_shader: StageSetShader = unsafe { transmute(*context_vtable.add(64)) };
    let ds_get_shader: StageGetShader = unsafe { transmute(*context_vtable.add(102)) };
    let cs_set_shader: StageSetShader = unsafe { transmute(*context_vtable.add(69)) };
    let cs_get_shader: StageGetShader = unsafe { transmute(*context_vtable.add(107)) };

    for (stage, set, get) in [
        ("GS", gs_set_shader, gs_get_shader),
        ("HS", hs_set_shader, hs_get_shader),
        ("DS", ds_set_shader, ds_get_shader),
        ("CS", cs_set_shader, cs_get_shader),
    ] {
        // SAFETY: `context` is live; the stage shader and class-instance array
        // are null, with a zero class-instance count as declared by d3d11.h.
        unsafe {
            set(context.as_ptr(), ptr::null_mut(), ptr::null(), 0);
        }

        let mut shader = ComPtr::null();
        let mut class_instances = [ComPtr::null()];
        let mut class_instance_count = class_instances.len() as u32;
        // SAFETY: shader and class-instance outputs plus the in/out count
        // match the stage GetShader ABI; guards release any unexpected refs.
        unsafe {
            get(
                context.as_ptr(),
                shader.as_mut_ptr(),
                class_instances.as_mut_ptr().cast::<*mut c_void>(),
                &mut class_instance_count,
            );
        }
        assert!(
            shader.is_null(),
            "{stage}GetShader returned a shader after {stage}SetShader(NULL, NULL, 0)"
        );
        assert_eq!(
            class_instance_count, 0,
            "{stage}GetShader did not report zero class instances"
        );
        assert!(
            class_instances[0].is_null(),
            "{stage}GetShader returned a class instance after clearing the stage shader"
        );
    }
}
