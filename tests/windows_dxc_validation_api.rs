//! Smoke tests for the DXC validator and optimizer COM APIs.
//!
//! DXC is loaded dynamically so this test remains buildable on Windows systems
//! that do not have the optional compiler runtime installed.

#![cfg(windows)]

use std::{
    ffi::{c_char, c_void},
    mem::transmute_copy,
    os::windows::ffi::OsStrExt,
    ptr,
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[link(name = "ole32")]
unsafe extern "system" {
    fn CoTaskMemFree(memory: *mut c_void);
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// CLSIDs and IIDs from Microsoft's dxcapi.h.
const CLSID_DXC_COMPILER: Guid = Guid {
    data1: 0x73e2_2d93,
    data2: 0xe6ce,
    data3: 0x47f3,
    data4: [0xb5, 0xbf, 0xf0, 0x66, 0x4f, 0x39, 0xc1, 0xb0],
};
const IID_IDXC_COMPILER3: Guid = Guid {
    data1: 0x228b_4687,
    data2: 0x5a6a,
    data3: 0x4730,
    data4: [0x90, 0x0c, 0x97, 0x02, 0xb2, 0x20, 0x3f, 0x54],
};
const IID_IDXC_RESULT: Guid = Guid {
    data1: 0x5834_6cda,
    data2: 0xdde7,
    data3: 0x4497,
    data4: [0x94, 0x61, 0x6f, 0x87, 0xaf, 0x5e, 0x06, 0x59],
};
const CLSID_DXC_VALIDATOR: Guid = Guid {
    data1: 0x8ca3_e215,
    data2: 0xf728,
    data3: 0x4cf3,
    data4: [0x8c, 0xdd, 0x88, 0xaf, 0x91, 0x75, 0x87, 0xa1],
};
const IID_IDXC_VALIDATOR: Guid = Guid {
    data1: 0xa6e8_2bd2,
    data2: 0x1fd7,
    data3: 0x4826,
    data4: [0x98, 0x11, 0x28, 0x57, 0xe7, 0x97, 0xf4, 0x9a],
};
const IID_IDXC_VALIDATOR2: Guid = Guid {
    data1: 0x458e_1fd1,
    data2: 0xb1b2,
    data3: 0x4750,
    data4: [0xa6, 0xe1, 0x9c, 0x10, 0xf0, 0x3b, 0xed, 0x92],
};
const CLSID_DXC_OPTIMIZER: Guid = Guid {
    data1: 0xae2c_d79f,
    data2: 0xcc22,
    data3: 0x453f,
    data4: [0x9b, 0x6b, 0xb1, 0x24, 0xe7, 0xa5, 0x20, 0x4c],
};
const IID_IDXC_OPTIMIZER: Guid = Guid {
    data1: 0x2574_0e2e,
    data2: 0x9cba,
    data3: 0x401b,
    data4: [0x91, 0x19, 0x4f, 0xb4, 0x2f, 0x39, 0xf2, 0x70],
};

const DXC_VALIDATOR_FLAGS_DEFAULT: u32 = 0;

struct Library(*mut c_void);

impl Drop for Library {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // All COM interfaces are dropped before the module is unloaded.
            unsafe {
                FreeLibrary(self.0);
            }
        }
    }
}

struct ComPtr(*mut c_void);

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 = method(self.0, 2);
                release(self.0);
            }
        }
    }
}

struct TaskMem(*mut c_void);

impl Drop for TaskMem {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                CoTaskMemFree(self.0);
            }
        }
    }
}

#[repr(C)]
struct DxcBuffer {
    ptr: *const c_void,
    size: u64,
    encoding: u32,
}

unsafe fn method<T: Copy>(this: *mut c_void, index: usize) -> T {
    let vtable = unsafe { *(this as *mut *mut *mut c_void) };
    unsafe { transmute_copy(&*vtable.add(index)) }
}

fn wide(value: &str) -> Vec<u16> {
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(Some(0))
        .collect()
}

fn assert_hresult(status: i32, operation: &str) {
    assert!(status >= 0, "{operation} failed: {status:#x}");
}

unsafe fn create_com_instance(
    create_fn: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
    class_id: &Guid,
    interface_id: &Guid,
    operation: &str,
) -> ComPtr {
    let mut raw = ptr::null_mut();
    let status = unsafe { create_fn(class_id, interface_id, &mut raw) };
    let instance = ComPtr(raw);
    assert_hresult(status, operation);
    assert!(!raw.is_null(), "{operation} returned a null interface");
    instance
}

unsafe fn compile_minimal_container(
    create_fn: unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32,
) -> ComPtr {
    let compiler = unsafe {
        create_com_instance(
            create_fn,
            &CLSID_DXC_COMPILER,
            &IID_IDXC_COMPILER3,
            "DxcCreateInstance(IDxcCompiler3)",
        )
    };

    let source = b"float4 main() : SV_Target { return float4(0.25, 0.5, 0.75, 1.0); }\n";
    let buffer = DxcBuffer {
        ptr: source.as_ptr().cast(),
        size: source.len() as u64,
        encoding: 0, // DXC_CP_ACP; this source is ASCII.
    };
    let args = [wide("-E"), wide("main"), wide("-T"), wide("ps_6_0")];
    let arg_ptrs: Vec<*const u16> = args.iter().map(|arg| arg.as_ptr()).collect();

    // IDxcCompiler3::Compile is vtable slot 3 after IUnknown.
    type Compile = unsafe extern "system" fn(
        *mut c_void,
        *const DxcBuffer,
        *const *const u16,
        u32,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> i32;
    let compile: Compile = unsafe { method(compiler.0, 3) };
    let mut result_raw = ptr::null_mut();
    let status = unsafe {
        compile(
            compiler.0,
            &buffer,
            arg_ptrs.as_ptr(),
            arg_ptrs.len() as u32,
            ptr::null_mut(),
            &IID_IDXC_RESULT,
            &mut result_raw,
        )
    };
    let result = ComPtr(result_raw);
    assert_hresult(status, "IDxcCompiler3::Compile");
    assert!(!result_raw.is_null(), "Compile returned a null result");

    // IDxcOperationResult::GetStatus/GetResult are slots 3 and 4.
    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    type GetResult = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    let get_status: GetStatus = unsafe { method(result.0, 3) };
    let mut operation_status = i32::MIN;
    let status = unsafe { get_status(result.0, &mut operation_status) };
    assert_hresult(status, "IDxcOperationResult::GetStatus(Compile)");
    assert_eq!(operation_status, 0, "DXC compilation did not succeed");

    let get_result: GetResult = unsafe { method(result.0, 4) };
    let mut object_raw = ptr::null_mut();
    let status = unsafe { get_result(result.0, &mut object_raw) };
    let object = ComPtr(object_raw);
    assert_hresult(status, "IDxcOperationResult::GetResult(Compile)");
    assert!(!object_raw.is_null(), "Compile returned no object blob");
    object
}

#[test]
fn dxc_validator_status_and_optimizer_pass_discovery() {
    let module = unsafe { LoadLibraryW(wide("dxcompiler.dll").as_ptr()) };
    if module.is_null() {
        eprintln!("skipping DXC validation test: dxcompiler.dll is unavailable");
        return;
    }
    let _library = Library(module);

    let export =
        unsafe { GetProcAddress(module, b"DxcCreateInstance\0".as_ptr().cast::<c_char>()) };
    if export.is_null() {
        eprintln!("skipping DXC validation test: DxcCreateInstance export is unavailable");
        return;
    }
    type DxcCreateInstance =
        unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> i32;
    let create_instance: DxcCreateInstance = unsafe { transmute_copy(&export) };

    // The compiler-produced object is a minimal, valid DXIL container.
    let object = unsafe { compile_minimal_container(create_instance) };

    // IDxcValidator::Validate is vtable slot 3; its IDxcOperationResult uses
    // GetStatus at slot 3. Both UUIDs and signatures are from dxcapi.h.
    let validator = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_VALIDATOR,
            &IID_IDXC_VALIDATOR,
            "DxcCreateInstance(IDxcValidator)",
        )
    };
    type Validate =
        unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *mut *mut c_void) -> i32;
    let validate: Validate = unsafe { method(validator.0, 3) };
    let mut validation_raw = ptr::null_mut();
    let status = unsafe {
        validate(
            validator.0,
            object.0,
            DXC_VALIDATOR_FLAGS_DEFAULT,
            &mut validation_raw,
        )
    };
    let validation = ComPtr(validation_raw);
    assert_hresult(status, "IDxcValidator::Validate");
    assert!(
        !validation_raw.is_null(),
        "IDxcValidator::Validate returned a null operation result"
    );

    type GetStatus = unsafe extern "system" fn(*mut c_void, *mut i32) -> i32;
    let get_status: GetStatus = unsafe { method(validation.0, 3) };
    let mut validation_status = i32::MIN;
    let status = unsafe { get_status(validation.0, &mut validation_status) };
    assert_hresult(status, "IDxcOperationResult::GetStatus(Validate)");
    assert_eq!(
        validation_status, 0,
        "DXC did not report successful shader validation"
    );

    // IDxcValidator2 extends IDxcValidator with ValidateWithDebug at slot 4.
    // A null optional debug buffer requests the ordinary validator behavior.
    let validator2 = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_VALIDATOR,
            &IID_IDXC_VALIDATOR2,
            "DxcCreateInstance(IDxcValidator2)",
        )
    };
    type ValidateWithDebug = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        u32,
        *const DxcBuffer,
        *mut *mut c_void,
    ) -> i32;
    let validate_with_debug: ValidateWithDebug = unsafe { method(validator2.0, 4) };
    let mut validation2_raw = ptr::null_mut();
    assert_hresult(
        unsafe {
            validate_with_debug(
                validator2.0,
                object.0,
                DXC_VALIDATOR_FLAGS_DEFAULT,
                ptr::null(),
                &mut validation2_raw,
            )
        },
        "IDxcValidator2::ValidateWithDebug",
    );
    let validation2 = ComPtr(validation2_raw);
    assert!(
        !validation2_raw.is_null(),
        "ValidateWithDebug returned a null operation result"
    );
    let get_status: GetStatus = unsafe { method(validation2.0, 3) };
    let mut validation2_status = i32::MIN;
    assert_hresult(
        unsafe { get_status(validation2.0, &mut validation2_status) },
        "IDxcOperationResult::GetStatus(ValidateWithDebug)",
    );
    assert_eq!(
        validation2_status, 0,
        "ValidateWithDebug rejected a compiler-produced shader"
    );

    // IDxcOptimizer::GetAvailablePassCount/GetAvailablePass are slots 3 and 4.
    let optimizer = unsafe {
        create_com_instance(
            create_instance,
            &CLSID_DXC_OPTIMIZER,
            &IID_IDXC_OPTIMIZER,
            "DxcCreateInstance(IDxcOptimizer)",
        )
    };
    type GetAvailablePassCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    type GetAvailablePass = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    let get_pass_count: GetAvailablePassCount = unsafe { method(optimizer.0, 3) };
    let mut pass_count = 0;
    let status = unsafe { get_pass_count(optimizer.0, &mut pass_count) };
    assert_hresult(status, "IDxcOptimizer::GetAvailablePassCount");
    assert!(pass_count > 0, "DXC reported no available optimizer passes");

    let get_pass: GetAvailablePass = unsafe { method(optimizer.0, 4) };
    let mut pass_raw = ptr::null_mut();
    let status = unsafe { get_pass(optimizer.0, 0, &mut pass_raw) };
    let pass = ComPtr(pass_raw);
    assert_hresult(status, "IDxcOptimizer::GetAvailablePass(0)");
    assert!(!pass_raw.is_null(), "GetAvailablePass returned a null pass");

    // Discover pass metadata instead of relying on version-specific names.
    // IDxcOptimizerPass::GetOptionName/GetDescription/GetOptionArgCount are
    // slots 3, 4 and 5.
    type GetPassText = unsafe extern "system" fn(*mut c_void, *mut *mut u16) -> i32;
    type GetOptionArgCount = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
    let get_option_name: GetPassText = unsafe { method(pass.0, 3) };
    let get_description: GetPassText = unsafe { method(pass.0, 4) };
    let get_option_arg_count: GetOptionArgCount = unsafe { method(pass.0, 5) };
    let mut option_name_raw = ptr::null_mut();
    let status = unsafe { get_option_name(pass.0, &mut option_name_raw) };
    let _option_name = TaskMem(option_name_raw.cast());
    assert_hresult(status, "IDxcOptimizerPass::GetOptionName");
    assert!(!option_name_raw.is_null(), "GetOptionName returned null");

    let mut description_raw = ptr::null_mut();
    let status = unsafe { get_description(pass.0, &mut description_raw) };
    let _description = TaskMem(description_raw.cast());
    assert_hresult(status, "IDxcOptimizerPass::GetDescription");
    assert!(!description_raw.is_null(), "GetDescription returned null");

    let mut option_arg_count = 0;
    let status = unsafe { get_option_arg_count(pass.0, &mut option_arg_count) };
    assert_hresult(status, "IDxcOptimizerPass::GetOptionArgCount");

    // Find a pass with at least one argument so both indexed metadata getters
    // are called with a valid index, regardless of the SDK's pass ordering.
    type GetOptionArgText = unsafe extern "system" fn(*mut c_void, u32, *mut *mut u16) -> i32;
    let mut found_option_argument = false;
    for index in 0..pass_count {
        let mut candidate_raw = ptr::null_mut();
        let status = unsafe { get_pass(optimizer.0, index, &mut candidate_raw) };
        let candidate = ComPtr(candidate_raw);
        assert_hresult(status, "IDxcOptimizer::GetAvailablePass");
        assert!(!candidate_raw.is_null(), "GetAvailablePass returned null");
        let get_candidate_arg_count: GetOptionArgCount = unsafe { method(candidate.0, 5) };
        let mut candidate_arg_count = 0;
        assert_hresult(
            unsafe { get_candidate_arg_count(candidate.0, &mut candidate_arg_count) },
            "IDxcOptimizerPass::GetOptionArgCount",
        );
        if candidate_arg_count == 0 {
            continue;
        }
        let get_arg_name: GetOptionArgText = unsafe { method(candidate.0, 6) };
        let get_arg_description: GetOptionArgText = unsafe { method(candidate.0, 7) };
        let mut arg_name_raw = ptr::null_mut();
        let mut arg_description_raw = ptr::null_mut();
        assert_hresult(
            unsafe { get_arg_name(candidate.0, 0, &mut arg_name_raw) },
            "IDxcOptimizerPass::GetOptionArgName",
        );
        let _arg_name = TaskMem(arg_name_raw.cast());
        assert!(!arg_name_raw.is_null(), "GetOptionArgName returned null");
        assert_hresult(
            unsafe { get_arg_description(candidate.0, 0, &mut arg_description_raw) },
            "IDxcOptimizerPass::GetOptionArgDescription",
        );
        let _arg_description = TaskMem(arg_description_raw.cast());
        assert!(
            !arg_description_raw.is_null(),
            "GetOptionArgDescription returned null"
        );
        found_option_argument = true;
        break;
    }
    assert!(
        found_option_argument,
        "DXC reported no optimizer pass with an argument"
    );

    // IDxcOptimizer::RunOptimizer is slot 5. Query the pass metadata, but do
    // not assume an arbitrary available pass applies to this shader. The
    // documented count-based signature permits an empty option list.
    type RunOptimizer = unsafe extern "system" fn(
        *mut c_void,
        *mut c_void,
        *const *const u16,
        u32,
        *mut *mut c_void,
        *mut *mut c_void,
    ) -> i32;
    let run_optimizer: RunOptimizer = unsafe { method(optimizer.0, 5) };
    let mut optimized_raw = ptr::null_mut();
    let status = unsafe {
        run_optimizer(
            optimizer.0,
            object.0,
            ptr::null(),
            0,
            &mut optimized_raw,
            ptr::null_mut(),
        )
    };
    let optimized = ComPtr(optimized_raw);
    assert_hresult(status, "IDxcOptimizer::RunOptimizer");
    assert!(
        !optimized_raw.is_null(),
        "IDxcOptimizer::RunOptimizer returned a null output module"
    );
    type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
    let get_output_size: GetBufferSize = unsafe { method(optimized.0, 4) };
    assert!(
        unsafe { get_output_size(optimized.0) } > 0,
        "IDxcOptimizer::RunOptimizer returned an empty output module"
    );
}
