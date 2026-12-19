//! Exercises D3DDisassemble10Effect with a runtime-created D3D10 effect.

#![cfg(windows)]

use std::ffi::{CString, c_char, c_void};
use std::ptr;

type HResult = i32;

#[repr(C)]
struct Blob {
    vtable: *const BlobVTable,
}

#[repr(C)]
struct BlobVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut Blob) -> u32,
    get_buffer_pointer: unsafe extern "system" fn(*mut Blob) -> *mut c_void,
    get_buffer_size: unsafe extern "system" fn(*mut Blob) -> usize,
}

struct BlobGuard(*mut Blob);

impl BlobGuard {
    fn bytes(&self) -> &[u8] {
        assert!(!self.0.is_null(), "native API returned a null blob");
        // SAFETY: this guard owns a live ID3DBlob and its buffer remains valid while borrowed.
        unsafe {
            let vtable = &*(*self.0).vtable;
            let len = (vtable.get_buffer_size)(self.0);
            if len == 0 {
                return &[];
            }
            let data = (vtable.get_buffer_pointer)(self.0).cast::<u8>();
            assert!(!data.is_null(), "blob has a null buffer with nonzero size");
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for BlobGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns the returned COM reference and releases it exactly once.
            unsafe { ((*(*self.0).vtable).release)(self.0) };
        }
    }
}

#[repr(C)]
struct ComUnknown {
    vtable: *const UnknownVTable,
}

#[repr(C)]
struct UnknownVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut ComUnknown) -> u32,
}

struct ComGuard(*mut ComUnknown);

impl Drop for ComGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the guard owns a live COM interface reference and releases it once.
            unsafe { ((*(*self.0).vtable).release)(self.0) };
        }
    }
}

#[repr(C)]
struct Effect {
    vtable: *const EffectVTable,
}

#[repr(C)]
struct EffectVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: *const c_void,
    is_valid: unsafe extern "system" fn(*mut Effect) -> i32,
    is_pool: *const c_void,
    get_device: *const c_void,
    get_desc: unsafe extern "system" fn(*mut Effect, *mut EffectDesc) -> HResult,
    get_constant_buffer_by_index: *const c_void,
    get_constant_buffer_by_name: *const c_void,
    get_variable_by_index: *const c_void,
    get_variable_by_name:
        unsafe extern "system" fn(*mut Effect, *const c_char) -> *mut EffectVariable,
    get_variable_by_semantic: *const c_void,
    get_technique_by_index: unsafe extern "system" fn(*mut Effect, u32) -> *mut EffectTechnique,
    get_technique_by_name:
        unsafe extern "system" fn(*mut Effect, *const c_char) -> *mut EffectTechnique,
}

#[repr(C)]
struct EffectDesc {
    is_child_effect: i32,
    constant_buffers: u32,
    shared_constant_buffers: u32,
    global_variables: u32,
    shared_global_variables: u32,
    techniques: u32,
}

#[repr(C)]
struct EffectVariable {
    vtable: *const EffectVariableVTable,
}

#[repr(C)]
struct EffectVariableVTable {
    is_valid: unsafe extern "system" fn(*mut EffectVariable) -> i32,
}

#[repr(C)]
struct EffectTechnique {
    vtable: *const EffectTechniqueVTable,
}

#[repr(C)]
struct EffectTechniqueVTable {
    is_valid: unsafe extern "system" fn(*mut EffectTechnique) -> i32,
    get_desc: unsafe extern "system" fn(*mut EffectTechnique, *mut TechniqueDesc) -> HResult,
    get_annotation_by_index: *const c_void,
    get_annotation_by_name: *const c_void,
    get_pass_by_index: unsafe extern "system" fn(*mut EffectTechnique, u32) -> *mut EffectPass,
    get_pass_by_name:
        unsafe extern "system" fn(*mut EffectTechnique, *const c_char) -> *mut EffectPass,
}

#[repr(C)]
struct TechniqueDesc {
    name: *const c_char,
    passes: u32,
    annotations: u32,
}

#[repr(C)]
struct EffectPass {
    vtable: *const EffectPassVTable,
}

#[repr(C)]
struct EffectPassVTable {
    is_valid: unsafe extern "system" fn(*mut EffectPass) -> i32,
}

type D3DCompile = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const c_char,
    *const c_void,
    *mut c_void,
    *const c_char,
    *const c_char,
    u32,
    u32,
    *mut *mut Blob,
    *mut *mut Blob,
) -> HResult;

type D3DDisassemble10Effect =
    unsafe extern "system" fn(*mut c_void, u32, *mut *mut Blob) -> HResult;

// From d3d10.h: adapter, driver type, software module, flags, SDK version, device.
type D3D10CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *mut c_void,
    u32,
    u32,
    *mut *mut ComUnknown,
) -> HResult;

// From d3d10effect.h: bytecode, length, FX flags, device, effect pool, effect.
type D3D10CreateEffectFromMemory = unsafe extern "system" fn(
    *const c_void,
    usize,
    u32,
    *mut ComUnknown,
    *mut ComUnknown,
    *mut *mut ComUnknown,
) -> HResult;

struct Library(*mut c_void);

impl Library {
    fn load(name: &str) -> Option<Self> {
        let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
        // SAFETY: name is nul-terminated UTF-16 as required by LoadLibraryW.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn symbol<T: Copy>(&self, name: &str) -> Option<T> {
        let name = CString::new(name).ok()?;
        // SAFETY: the module is live and name is nul-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
            // SAFETY: the caller supplies the documented function type for this export.
            Some(unsafe { std::mem::transmute_copy(&address) })
        }
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryW and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[test]
fn fxc_disassemble10effect_accepts_a_live_warp_effect() {
    let Some(compiler) = Library::load("d3dcompiler_47.dll") else {
        eprintln!("deferred D3DDisassemble10Effect: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = compiler.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("deferred D3DDisassemble10Effect: D3DCompile export is unavailable");
        return;
    };
    let Some(disassemble) = compiler.symbol::<D3DDisassemble10Effect>("D3DDisassemble10Effect")
    else {
        eprintln!("deferred D3DDisassemble10Effect: export is unavailable");
        return;
    };

    let Some(d3d10) = Library::load("d3d10.dll") else {
        eprintln!("deferred D3DDisassemble10Effect: d3d10.dll is unavailable");
        return;
    };
    let Some(create_device) = d3d10.symbol::<D3D10CreateDevice>("D3D10CreateDevice") else {
        eprintln!("deferred D3DDisassemble10Effect: D3D10CreateDevice export is unavailable");
        return;
    };
    let Some(create_effect) =
        d3d10.symbol::<D3D10CreateEffectFromMemory>("D3D10CreateEffectFromMemory")
    else {
        eprintln!(
            "deferred D3DDisassemble10Effect: D3D10CreateEffectFromMemory export is unavailable"
        );
        return;
    };

    // A self-contained Effects 4.0 fixture with one named global and one pixel-shader pass.
    let source = br#"
float4 FixtureColor = float4(1.0, 0.0, 0.0, 1.0);
float4 PS() : SV_Target { return FixtureColor; }
technique10 T {
    pass P {
        SetPixelShader(CompileShader(ps_4_0, PS()));
    }
}
"#;
    let mut raw_bytecode = ptr::null_mut();
    let mut raw_errors = ptr::null_mut();
    // SAFETY: source/output pointers are valid; returned blobs are immediately guarded.
    let compile_hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            c"fx_4_0".as_ptr(),
            0,
            0,
            &mut raw_bytecode,
            &mut raw_errors,
        )
    };
    let bytecode = BlobGuard(raw_bytecode);
    let errors = BlobGuard(raw_errors);
    assert!(
        compile_hr >= 0,
        "D3DCompile(fx_4_0) failed ({compile_hr:#x}): {}",
        String::from_utf8_lossy(errors.bytes())
    );
    assert!(
        !bytecode.bytes().is_empty(),
        "FXC returned empty effect bytecode"
    );

    // D3D10_DRIVER_TYPE_WARP = 5; D3D10_SDK_VERSION = 29.
    const DRIVER_TYPE_WARP: u32 = 5;
    const SDK_VERSION: u32 = 29;
    let mut raw_device = ptr::null_mut();
    // SAFETY: null adapter/software select the standard runtime path; output is guarded below.
    let device_hr = unsafe {
        create_device(
            ptr::null_mut(),
            DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            SDK_VERSION,
            &mut raw_device,
        )
    };
    let device = ComGuard(raw_device);
    if device_hr < 0 {
        assert!(
            device.0.is_null(),
            "failed D3D10CreateDevice unexpectedly returned an interface"
        );
        eprintln!(
            "deferred D3DDisassemble10Effect: D3D10 WARP device creation is unavailable \
             ({device_hr:#x})"
        );
        return;
    }
    assert!(
        !device.0.is_null(),
        "D3D10CreateDevice succeeded with a null device"
    );

    let mut raw_effect = ptr::null_mut();
    // SAFETY: bytecode and device remain live for the call; no effect pool is needed; output is
    // guarded immediately. This matches D3D10CreateEffectFromMemory in d3d10effect.h.
    let effect_hr = unsafe {
        create_effect(
            bytecode.bytes().as_ptr().cast(),
            bytecode.bytes().len(),
            0,
            device.0,
            ptr::null_mut(),
            &mut raw_effect,
        )
    };
    let effect = ComGuard(raw_effect);
    assert!(
        effect_hr >= 0,
        "D3D10CreateEffectFromMemory failed ({effect_hr:#x})"
    );
    assert!(
        !effect.0.is_null(),
        "D3D10CreateEffectFromMemory succeeded with a null effect"
    );

    // d3d10effect.h: ID3D10Effect inherits IUnknown, so GetDesc is vtable slot 6,
    // GetVariableByName slot 10, and GetTechniqueByIndex slot 12 (including IUnknown).
    let effect_interface = effect.0.cast::<Effect>();
    // SAFETY: the factory returned a live ID3D10Effect and its vtable follows d3d10effect.h.
    let effect_vtable = unsafe { &*(*effect_interface).vtable };
    // SAFETY: this method is ID3D10Effect::IsValid in the documented vtable.
    assert_ne!(unsafe { (effect_vtable.is_valid)(effect_interface) }, 0);

    let mut raw_effect_desc = std::mem::MaybeUninit::<EffectDesc>::uninit();
    // SAFETY: output has the documented D3D10_EFFECT_DESC layout and is initialized on success.
    let desc_hr =
        unsafe { (effect_vtable.get_desc)(effect_interface, raw_effect_desc.as_mut_ptr()) };
    assert_eq!(desc_hr, 0, "ID3D10Effect::GetDesc should succeed");
    // SAFETY: successful GetDesc initialized the complete descriptor.
    let effect_desc = unsafe { raw_effect_desc.assume_init() };
    assert_eq!(effect_desc.techniques, 1, "fixture contains one technique");
    assert!(
        effect_desc.global_variables >= 1,
        "fixture exposes its named global variable"
    );

    // SAFETY: the name is nul-terminated, and the returned technique is borrowed from effect.
    let technique = unsafe { (effect_vtable.get_technique_by_index)(effect_interface, 0) };
    assert!(
        !technique.is_null(),
        "technique index zero should be present"
    );
    // ID3D10EffectTechnique is an effect-owned borrowed interface, not an independently released
    // COM reference; it remains usable while `effect` is alive.
    // SAFETY: GetTechniqueByIndex returned the fixture's live technique.
    let technique_vtable = unsafe { &*(*technique).vtable };
    // SAFETY: IsValid is slot 0 in ID3D10EffectTechnique per d3d10effect.h.
    assert_ne!(unsafe { (technique_vtable.is_valid)(technique) }, 0);

    // d3d10effect.h places ID3D10Effect::GetTechniqueByName at vtable slot 13, after
    // GetTechniqueByIndex at slot 12. The returned technique is borrowed from effect.
    // SAFETY: the name is nul-terminated and names the live fixture technique.
    let named_technique =
        unsafe { (effect_vtable.get_technique_by_name)(effect_interface, c"T".as_ptr()) };
    assert!(
        !named_technique.is_null(),
        "technique named T should be present"
    );
    // SAFETY: GetTechniqueByName returned an effect-owned borrowed technique view.
    let named_technique_vtable = unsafe { &*(*named_technique).vtable };
    // SAFETY: IsValid is slot 0 in ID3D10EffectTechnique per d3d10effect.h.
    assert_ne!(
        unsafe { (named_technique_vtable.is_valid)(named_technique) },
        0
    );

    let mut raw_technique_desc = std::mem::MaybeUninit::<TechniqueDesc>::uninit();
    // SAFETY: output has the documented D3D10_TECHNIQUE_DESC layout.
    let technique_desc_hr =
        unsafe { (technique_vtable.get_desc)(technique, raw_technique_desc.as_mut_ptr()) };
    assert_eq!(
        technique_desc_hr, 0,
        "ID3D10EffectTechnique::GetDesc should succeed"
    );
    // SAFETY: successful GetDesc initialized the complete descriptor.
    let technique_desc = unsafe { raw_technique_desc.assume_init() };
    assert_eq!(
        technique_desc.passes, 1,
        "fixture technique contains one pass"
    );
    assert!(
        !technique_desc.name.is_null(),
        "fixture technique descriptor should include its name"
    );
    // SAFETY: the descriptor's name is a runtime-owned nul-terminated string, valid while effect
    // remains alive.
    let technique_name = unsafe { std::ffi::CStr::from_ptr(technique_desc.name) };
    assert_eq!(technique_name.to_bytes(), b"T");

    // SAFETY: the named variable is present in the fixture; the returned view is borrowed from
    // effect and must not be independently released.
    let variable =
        unsafe { (effect_vtable.get_variable_by_name)(effect_interface, c"FixtureColor".as_ptr()) };
    assert!(
        !variable.is_null(),
        "named fixture variable should be returned"
    );
    // SAFETY: GetVariableByName returned the borrowed ID3D10EffectVariable view.
    let variable_vtable = unsafe { &*(*variable).vtable };
    // SAFETY: IsValid is slot 0 in ID3D10EffectVariable per d3d10effect.h.
    assert_ne!(unsafe { (variable_vtable.is_valid)(variable) }, 0);

    // ID3D10EffectTechnique::GetPassByIndex is vtable slot 4. Passes are likewise borrowed.
    // SAFETY: index zero is within the one-pass technique described above.
    let pass = unsafe { (technique_vtable.get_pass_by_index)(technique, 0) };
    assert!(!pass.is_null(), "pass index zero should be present");
    // SAFETY: GetPassByIndex returned the live, effect-owned ID3D10EffectPass view.
    let pass_vtable = unsafe { &*(*pass).vtable };
    // SAFETY: IsValid is slot 0 in ID3D10EffectPass per d3d10effect.h.
    assert_ne!(unsafe { (pass_vtable.is_valid)(pass) }, 0);

    // d3d10effect.h places GetPassByName at technique vtable slot 5, after GetPassByIndex
    // at slot 4. The returned pass is borrowed and remains valid with effect alive.
    // SAFETY: the name is nul-terminated and names the fixture's sole pass.
    let named_pass = unsafe { (technique_vtable.get_pass_by_name)(technique, c"P".as_ptr()) };
    assert!(!named_pass.is_null(), "pass named P should be present");
    // SAFETY: GetPassByName returned the live, effect-owned ID3D10EffectPass view.
    let named_pass_vtable = unsafe { &*(*named_pass).vtable };
    // SAFETY: IsValid is slot 0 in ID3D10EffectPass per d3d10effect.h.
    assert_ne!(unsafe { (named_pass_vtable.is_valid)(named_pass) }, 0);

    let mut raw_disassembly = ptr::null_mut();
    // SAFETY: effect is a live ID3D10Effect; the output blob is guarded immediately.
    let disassemble_hr = unsafe { disassemble(effect.0.cast(), 0, &mut raw_disassembly) };
    let disassembly = BlobGuard(raw_disassembly);
    assert_eq!(
        disassemble_hr, 0,
        "D3DDisassemble10Effect should accept the live Effects 4.0 object"
    );
    assert!(
        !disassembly.bytes().is_empty(),
        "D3DDisassemble10Effect should return nonempty text"
    );
}
