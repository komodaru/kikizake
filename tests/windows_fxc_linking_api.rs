//! Focused native contract checks for FXC function-linking and module APIs.

#![cfg(windows)]

use std::ffi::{CString, c_char, c_void};
use std::ptr;

type HResult = i32;

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

// IIDs and interface declarations are from the bundled d3d11shader.h.
const IID_ID3D11_MODULE_INSTANCE: Guid = Guid {
    data1: 0x469e_07f7,
    data2: 0x045a,
    data3: 0x48d5,
    data4: [0xaa, 0x12, 0x68, 0xa4, 0x78, 0xcd, 0xf7, 0x5d],
};
const IID_ID3D11_MODULE: Guid = Guid {
    data1: 0xcac7_01ee,
    data2: 0x80fc,
    data3: 0x4122,
    data4: [0x82, 0x42, 0x10, 0xb3, 0x9c, 0x8c, 0xec, 0x34],
};
const IID_ID3D11_LINKER: Guid = Guid {
    data1: 0x59a6_cd0e,
    data2: 0xe10d,
    data3: 0x4c1f,
    data4: [0x88, 0xc0, 0x63, 0xab, 0xa1, 0xda, 0xf3, 0x0e],
};
const IID_ID3D11_FUNCTION_LINKING_GRAPH: Guid = Guid {
    data1: 0x5413_3220,
    data2: 0x1ce8,
    data3: 0x43d3,
    data4: [0x82, 0x36, 0x98, 0x55, 0xc5, 0xce, 0xec, 0xff],
};

#[repr(C)]
struct Unknown {
    vtable: *const UnknownVTable,
}

#[repr(C)]
struct UnknownVTable {
    query_interface:
        unsafe extern "system" fn(*mut Unknown, *const Guid, *mut *mut c_void) -> HResult,
    add_ref: unsafe extern "system" fn(*mut Unknown) -> u32,
    release: unsafe extern "system" fn(*mut Unknown) -> u32,
}

struct ComGuard<T>(*mut T);

impl<T> ComGuard<T> {
    fn from_raw(raw: *mut T) -> Self {
        Self(raw)
    }

    fn as_ptr(&self) -> *mut T {
        assert!(!self.0.is_null(), "FXC returned a null COM interface");
        self.0
    }
}

impl<T> Drop for ComGuard<T> {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: all interfaces in this test inherit IUnknown as their first three vtable
            // entries, and this guard owns the returned reference.
            unsafe {
                let unknown = self.0.cast::<Unknown>();
                ((*(*unknown).vtable).release)(unknown);
            }
        }
    }
}

fn assert_interface_iid<T>(interface: &ComGuard<T>, iid: &Guid) {
    let unknown = interface.as_ptr().cast::<Unknown>();
    let mut queried = ptr::null_mut();
    // SAFETY: the live COM object starts with IUnknown, iid is a valid GUID, and queried is a
    // writable output pointer. The returned reference is owned by a guard below.
    let hr = unsafe { ((*(*unknown).vtable).query_interface)(unknown, iid, &mut queried) };
    let queried = ComGuard::from_raw(queried.cast::<Unknown>());
    assert_eq!(hr, 0, "QueryInterface should accept the interface IID");
    assert!(
        !queried.0.is_null(),
        "QueryInterface returned a null interface"
    );
}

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
        assert!(!self.0.is_null(), "FXC returned a null ID3DBlob");
        // SAFETY: this guard owns the ID3DBlob, so its buffer remains live for the borrow.
        unsafe {
            let vtable = &*(*self.0).vtable;
            let len = (vtable.get_buffer_size)(self.0);
            if len == 0 {
                return &[];
            }
            let data = (vtable.get_buffer_pointer)(self.0).cast::<u8>();
            assert!(!data.is_null(), "ID3DBlob has a null nonempty buffer");
            std::slice::from_raw_parts(data, len)
        }
    }
}

impl Drop for BlobGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this guard owns the returned blob and releases it exactly once.
            unsafe { ((*(*self.0).vtable).release)(self.0) };
        }
    }
}

// D3D11_PARAMETER_DESC from d3d11shader.h.
#[repr(C)]
#[derive(Clone, Copy)]
struct ParameterDesc {
    name: *const c_char,
    semantic_name: *const c_char,
    variable_type: u32,
    variable_class: u32,
    rows: u32,
    columns: u32,
    interpolation_mode: u32,
    flags: u32,
    first_in_register: u32,
    first_in_component: u32,
    first_out_register: u32,
    first_out_component: u32,
}

#[repr(C)]
struct LinkingNode {
    vtable: *const LinkingNodeVTable,
}

#[repr(C)]
struct LinkingNodeVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut LinkingNode) -> u32,
}

#[repr(C)]
struct ModuleInstance {
    vtable: *const ModuleInstanceVTable,
}

#[repr(C)]
struct ModuleInstanceVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut ModuleInstance) -> u32,
}

type SetSignature = unsafe extern "system" fn(
    *mut FunctionLinkingGraph,
    *const ParameterDesc,
    u32,
    *mut *mut LinkingNode,
) -> HResult;
type PassValue = unsafe extern "system" fn(
    *mut FunctionLinkingGraph,
    *mut LinkingNode,
    i32,
    *mut LinkingNode,
    i32,
) -> HResult;
type GetGraphLastError =
    unsafe extern "system" fn(*mut FunctionLinkingGraph, *mut *mut Blob) -> HResult;
type CreateGraphInstance = unsafe extern "system" fn(
    *mut FunctionLinkingGraph,
    *mut *mut ModuleInstance,
    *mut *mut Blob,
) -> HResult;

#[repr(C)]
struct FunctionLinkingGraph {
    vtable: *const FunctionLinkingGraphVTable,
}

#[repr(C)]
struct FunctionLinkingGraphVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut FunctionLinkingGraph) -> u32,
    create_module_instance: CreateGraphInstance,
    set_input_signature: SetSignature,
    set_output_signature: SetSignature,
    call_function: *const c_void,
    pass_value: PassValue,
    pass_value_with_swizzle: *const c_void,
    get_last_error: GetGraphLastError,
    generate_hlsl: *const c_void,
}

type CreateModuleInstance =
    unsafe extern "system" fn(*mut Module, *const c_char, *mut *mut ModuleInstance) -> HResult;

#[repr(C)]
struct Module {
    vtable: *const ModuleVTable,
}

#[repr(C)]
struct ModuleVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut Module) -> u32,
    create_instance: CreateModuleInstance,
}

type UseLibrary = unsafe extern "system" fn(*mut Linker, *mut ModuleInstance) -> HResult;

#[repr(C)]
struct Linker {
    vtable: *const LinkerVTable,
}

#[repr(C)]
struct LinkerVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: unsafe extern "system" fn(*mut Linker) -> u32,
    link: *const c_void,
    use_library: UseLibrary,
    add_clip_plane_from_cbuffer: *const c_void,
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
type D3DCreateFunctionLinkingGraph =
    unsafe extern "system" fn(u32, *mut *mut FunctionLinkingGraph) -> HResult;
type D3DCreateLinker = unsafe extern "system" fn(*mut *mut Linker) -> HResult;
type D3DLoadModule = unsafe extern "system" fn(*const c_void, usize, *mut *mut Module) -> HResult;

struct CompilerLibrary(*mut c_void);

impl CompilerLibrary {
    fn load() -> Option<Self> {
        let dll: Vec<u16> = "d3dcompiler_47.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: dll is nul-terminated UTF-16 as required by LoadLibraryW.
        let module = unsafe { LoadLibraryW(dll.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn symbol<T: Copy>(&self, name: &str) -> Option<T> {
        let name = CString::new(name).ok()?;
        // SAFETY: the module remains loaded and name is nul-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        if address.is_null() {
            None
        } else {
            assert_eq!(std::mem::size_of::<T>(), std::mem::size_of_val(&address));
            // SAFETY: caller chooses the declared type corresponding to this named export.
            Some(unsafe { std::mem::transmute_copy(&address) })
        }
    }
}

impl Drop for CompilerLibrary {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryW and is released exactly once.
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
fn fxc_function_linking_graph_module_load_and_use_library() {
    let Some(library) = CompilerLibrary::load() else {
        eprintln!("skipping FXC linking checks: d3dcompiler_47.dll is unavailable");
        return;
    };
    let Some(compile) = library.symbol::<D3DCompile>("D3DCompile") else {
        eprintln!("skipping FXC linking checks: D3DCompile export is unavailable");
        return;
    };
    let Some(create_graph) =
        library.symbol::<D3DCreateFunctionLinkingGraph>("D3DCreateFunctionLinkingGraph")
    else {
        eprintln!(
            "skipping FXC linking checks: D3DCreateFunctionLinkingGraph export is unavailable"
        );
        return;
    };
    let Some(create_linker) = library.symbol::<D3DCreateLinker>("D3DCreateLinker") else {
        eprintln!("skipping FXC linking checks: D3DCreateLinker export is unavailable");
        return;
    };
    let Some(load_module) = library.symbol::<D3DLoadModule>("D3DLoadModule") else {
        eprintln!("skipping FXC linking checks: D3DLoadModule export is unavailable");
        return;
    };

    // Use compiler-produced library bytecode as a fixture; its contents are deliberately opaque.
    let source = b"export float4 main(float4 color : COLOR) : SV_Target { return color; }\n";
    let mut raw_compiled = ptr::null_mut();
    let mut raw_compile_errors = ptr::null_mut();
    // SAFETY: source and output pointers are valid; the returned blobs are immediately guarded.
    let compile_hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null(),
            c"lib_5_0".as_ptr(),
            0,
            0,
            &mut raw_compiled,
            &mut raw_compile_errors,
        )
    };
    let compiled = BlobGuard(raw_compiled);
    let _compile_errors = BlobGuard(raw_compile_errors);
    assert_eq!(
        compile_hr,
        0,
        "D3DCompile should accept the library fixture: {}",
        if _compile_errors.0.is_null() {
            String::from("(no compiler diagnostics)")
        } else {
            String::from_utf8_lossy(_compile_errors.bytes()).into_owned()
        }
    );
    let bytecode = compiled.bytes();
    assert!(
        !bytecode.is_empty(),
        "compiled library bytecode should be nonempty"
    );

    // D3DCreateFunctionLinkingGraph(flags, graph), per d3dcompiler.h.
    let mut raw_graph = ptr::null_mut();
    // SAFETY: flags are zero and raw_graph is a valid output pointer.
    let graph_hr = unsafe { create_graph(0, &mut raw_graph) };
    let graph = ComGuard::from_raw(raw_graph);
    assert_eq!(graph_hr, 0, "D3DCreateFunctionLinkingGraph should succeed");
    assert_interface_iid(&graph, &IID_ID3D11_FUNCTION_LINKING_GRAPH);

    // D3D11_PARAMETER_DESC: float4 vector signatures using a regular input semantic and a pixel
    // render-target output semantic.
    let input_parameter = ParameterDesc {
        name: c"color".as_ptr(),
        semantic_name: c"TEXCOORD".as_ptr(),
        variable_type: 3,  // D3D_SVT_FLOAT
        variable_class: 1, // D3D_SVC_VECTOR
        rows: 1,
        columns: 4,
        interpolation_mode: 2, // D3D_INTERPOLATION_LINEAR
        flags: 0,
        first_in_register: 0,
        first_in_component: 0,
        first_out_register: 0,
        first_out_component: 0,
    };
    let output_parameter = ParameterDesc {
        name: c"result".as_ptr(),
        semantic_name: c"SV_Target".as_ptr(),
        interpolation_mode: 0, // D3D_INTERPOLATION_UNDEFINED for shader outputs.
        ..input_parameter
    };
    let graph_vtable = unsafe { &*(*graph.as_ptr()).vtable };
    let mut raw_input = ptr::null_mut();
    // SAFETY: input_parameter has the bundled header's layout and lives through the call.
    let input_hr = unsafe {
        (graph_vtable.set_input_signature)(graph.as_ptr(), &input_parameter, 1, &mut raw_input)
    };
    let input = ComGuard::from_raw(raw_input);
    assert_eq!(
        input_hr, 0,
        "SetInputSignature should accept the float4 fixture"
    );
    assert!(!input.0.is_null(), "SetInputSignature returned a null node");

    let mut raw_output = ptr::null_mut();
    // SAFETY: output_parameter has the bundled header's layout and lives through the call.
    let output_hr = unsafe {
        (graph_vtable.set_output_signature)(graph.as_ptr(), &output_parameter, 1, &mut raw_output)
    };
    let output = ComGuard::from_raw(raw_output);
    let output_diagnostic = if output_hr == 0 {
        String::new()
    } else {
        let mut raw_error = ptr::null_mut();
        // SAFETY: graph is live and the error output is writable.
        let _ = unsafe { (graph_vtable.get_last_error)(graph.as_ptr(), &mut raw_error) };
        let error = BlobGuard(raw_error);
        if error.0.is_null() {
            String::from("(no graph diagnostic)")
        } else {
            String::from_utf8_lossy(error.bytes()).into_owned()
        }
    };
    assert_eq!(
        output_hr, 0,
        "SetOutputSignature should accept the float4 fixture: {output_diagnostic}"
    );
    assert!(
        !output.0.is_null(),
        "SetOutputSignature returned a null node"
    );

    // PassValue(src, src_parameter_index, dst, dst_parameter_index), per d3d11shader.h.
    // SAFETY: input/output are live graph nodes and each has one parameter (index zero).
    let pass_hr =
        unsafe { (graph_vtable.pass_value)(graph.as_ptr(), input.as_ptr(), 0, output.as_ptr(), 0) };
    assert_eq!(pass_hr, 0, "PassValue should connect the graph signatures");

    let mut raw_graph_instance = ptr::null_mut();
    let mut raw_graph_error = ptr::null_mut();
    // SAFETY: output slots are valid; both returned COM objects are guarded.
    let instance_hr = unsafe {
        (graph_vtable.create_module_instance)(
            graph.as_ptr(),
            &mut raw_graph_instance,
            &mut raw_graph_error,
        )
    };
    let graph_instance = ComGuard::from_raw(raw_graph_instance);
    let _graph_error = BlobGuard(raw_graph_error);
    assert_eq!(
        instance_hr, 0,
        "CreateModuleInstance should materialize the graph"
    );
    assert!(
        !graph_instance.0.is_null(),
        "graph returned a null module instance"
    );

    // Load the compiler-produced library module and instantiate its `main` entry.
    let mut raw_module = ptr::null_mut();
    // SAFETY: bytecode points to the live compiler-produced blob for this call.
    let load_hr = unsafe { load_module(bytecode.as_ptr().cast(), bytecode.len(), &mut raw_module) };
    let module = ComGuard::from_raw(raw_module);
    assert_eq!(
        load_hr, 0,
        "D3DLoadModule should load compiler-produced library bytecode"
    );
    assert_interface_iid(&module, &IID_ID3D11_MODULE);

    let mut raw_module_instance = ptr::null_mut();
    // SAFETY: module is live, namespace is nul-terminated, and output pointer is valid.
    let create_instance_hr = unsafe {
        ((*(*module.as_ptr()).vtable).create_instance)(
            module.as_ptr(),
            c"".as_ptr(),
            &mut raw_module_instance,
        )
    };
    let module_instance = ComGuard::from_raw(raw_module_instance);
    assert_eq!(
        create_instance_hr, 0,
        "ID3D11Module::CreateInstance should succeed"
    );
    assert_interface_iid(&module_instance, &IID_ID3D11_MODULE_INSTANCE);

    let mut raw_linker = ptr::null_mut();
    // SAFETY: raw_linker is a valid output pointer.
    let linker_hr = unsafe { create_linker(&mut raw_linker) };
    let linker = ComGuard::from_raw(raw_linker);
    assert_eq!(linker_hr, 0, "D3DCreateLinker should succeed");
    assert_interface_iid(&linker, &IID_ID3D11_LINKER);

    // UseLibrary(instance), per ID3D11Linker in d3d11shader.h. The test intentionally avoids
    // assuming a particular linker target/profile is enabled by every d3dcompiler_47 runtime.
    // SAFETY: linker and the compiler-loaded module instance are live for the call.
    let use_library_hr = unsafe {
        ((*(*linker.as_ptr()).vtable).use_library)(linker.as_ptr(), module_instance.as_ptr())
    };
    assert_eq!(
        use_library_hr, 0,
        "ID3D11Linker::UseLibrary should accept the loaded module instance"
    );
}
