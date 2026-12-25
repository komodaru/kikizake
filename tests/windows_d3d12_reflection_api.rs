//! Native smoke coverage for the complete Direct3D 12 shader reflection surface.
//!
//! Reflection child interfaces are compiler-owned lightweight objects rather
//! than independently owned COM references, so the test calls their methods but
//! deliberately does not Release them. The top-level reflection objects are
//! normal COM references owned through ComPtr.

#![cfg(windows)]

mod native {
    pub mod d3d12_surface;
}

use native::d3d12_surface::*;
use std::ffi::c_void;
use std::ptr;

const IID_D3D12_SHADER_REFLECTION: Guid = guid(
    0x5a58797d,
    0xa72c,
    0x478d,
    [0x8b, 0xa2, 0xef, 0xc6, 0xb0, 0xef, 0xe8, 0x8e],
);
const IID_D3D12_LIBRARY_REFLECTION: Guid = guid(
    0x8e349d19,
    0x54db,
    0x4a56,
    [0x9d, 0xc9, 0x11, 0x9d, 0x87, 0xbd, 0xb8, 0x04],
);

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn accepted(hr: HResult, operation: &str) {
    if hr < 0 {
        eprintln!("{operation}: HRESULT {hr:#010x}");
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

type D3DReflect =
    unsafe extern "system" fn(*const c_void, usize, *const Guid, *mut *mut c_void) -> HResult;

fn compile_shader(source: &'static [u8], entry: *const i8, target: *const i8) -> Option<ComPtr> {
    let compiler = Module::load(b"d3dcompiler_47.dll\0")?;
    let compile: D3DCompile = compiler.export(b"D3DCompile\0")?;
    let mut bytecode = ComPtr::null();
    let mut errors = ComPtr::null();
    // SAFETY: the source is valid static memory and outputs are writable.
    let hr = unsafe {
        compile(
            source.as_ptr().cast(),
            source.len(),
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            entry,
            target,
            0,
            0,
            bytecode.as_mut_ptr(),
            errors.as_mut_ptr(),
        )
    };
    (hr >= 0 && !bytecode.is_null()).then_some(bytecode)
}

fn blob_memory(blob: *mut c_void) -> (*const c_void, usize) {
    unsafe {
        type GetBufferPointer = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
        type GetBufferSize = unsafe extern "system" fn(*mut c_void) -> usize;
        let pointer: GetBufferPointer = vtable(blob, 3);
        let size: GetBufferSize = vtable(blob, 4);
        (pointer(blob), size(blob))
    }
}

fn reflection_for(bytecode: *mut c_void, iid: &Guid, library: bool) -> Option<ComPtr> {
    let compiler = Module::load(b"d3dcompiler_47.dll\0")?;
    let export_name = if library {
        b"D3DReflectLibrary\0".as_slice()
    } else {
        b"D3DReflect\0".as_slice()
    };
    let reflect: D3DReflect = compiler.export(export_name)?;
    let (bytes, len) = blob_memory(bytecode);
    let mut reflection = ComPtr::null();
    // SAFETY: bytecode memory is live and output storage is writable.
    let hr = unsafe { reflect(bytes, len, iid, reflection.as_mut_ptr()) };
    (hr >= 0 && !reflection.is_null()).then_some(reflection)
}

fn opaque_output<const WORDS: usize>() -> [u64; WORDS] {
    [0u64; WORDS]
}

#[test]
fn d3d12_shader_reflection_entrypoints() {
    let source = b"cbuffer Params { float4 value; };\n\
RWByteAddressBuffer output : register(u0);\n\
[numthreads(1, 1, 1)]\n\
void main(uint3 id : SV_DispatchThreadID) { output.Store(0, asuint(value.x + id.x)); }\n";
    let Some(bytecode) = compile_shader(source, c"main".as_ptr(), c"cs_5_1".as_ptr()) else {
        skip("D3DCompile cs_5_1 is unavailable");
        return;
    };
    let Some(reflection) = reflection_for(bytecode.0, &IID_D3D12_SHADER_REFLECTION, false) else {
        skip("ID3D12ShaderReflection creation is unavailable");
        return;
    };

    unsafe {
        type GetDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
        type GetByIndex = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
        type GetByName = unsafe extern "system" fn(*mut c_void, *const i8) -> *mut c_void;
        type GetBinding = unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> HResult;
        type GetBindingName =
            unsafe extern "system" fn(*mut c_void, *const i8, *mut c_void) -> HResult;
        type CountMethod = unsafe extern "system" fn(*mut c_void) -> u32;
        type BoolMethod = unsafe extern "system" fn(*mut c_void) -> i32;
        type U64Method = unsafe extern "system" fn(*mut c_void) -> u64;

        let get_desc: GetDesc = vtable(reflection.0, 3);
        let mut shader_desc = opaque_output::<32>();
        let hr = get_desc(reflection.0, shader_desc.as_mut_ptr().cast());
        accepted(hr, "ID3D12ShaderReflection::GetDesc");

        let by_index: GetByIndex = vtable(reflection.0, 4);
        let constant_buffer = by_index(reflection.0, 0);
        let by_name: GetByName = vtable(reflection.0, 5);
        let named_buffer = by_name(reflection.0, c"Params".as_ptr());

        let binding: GetBinding = vtable(reflection.0, 6);
        let mut binding_desc = opaque_output::<16>();
        let hr = binding(reflection.0, 0, binding_desc.as_mut_ptr().cast());
        accepted(hr, "ID3D12ShaderReflection::GetResourceBindingDesc");

        for (slot, operation) in [
            (7usize, "ID3D12ShaderReflection::GetInputParameterDesc"),
            (8, "ID3D12ShaderReflection::GetOutputParameterDesc"),
            (9, "ID3D12ShaderReflection::GetPatchConstantParameterDesc"),
        ] {
            let parameter: GetBinding = vtable(reflection.0, slot);
            let mut parameter_desc = opaque_output::<16>();
            let hr = parameter(reflection.0, 0, parameter_desc.as_mut_ptr().cast());
            accepted(hr, operation);
        }

        let variable_by_name: GetByName = vtable(reflection.0, 10);
        let variable = variable_by_name(reflection.0, c"value".as_ptr());
        let binding_by_name: GetBindingName = vtable(reflection.0, 11);
        let hr = binding_by_name(
            reflection.0,
            c"output".as_ptr(),
            binding_desc.as_mut_ptr().cast(),
        );
        accepted(hr, "ID3D12ShaderReflection::GetResourceBindingDescByName");

        for slot in [12usize, 13, 14, 15, 18] {
            let count: CountMethod = vtable(reflection.0, slot);
            let _count = count(reflection.0);
        }
        let input_primitive: CountMethod = vtable(reflection.0, 16);
        let _primitive = input_primitive(reflection.0);
        let sample_frequency: BoolMethod = vtable(reflection.0, 17);
        let _sample_frequency = sample_frequency(reflection.0);

        type GetMinFeatureLevel = unsafe extern "system" fn(*mut c_void, *mut u32) -> HResult;
        let min_feature_level: GetMinFeatureLevel = vtable(reflection.0, 19);
        let mut level = 0u32;
        let hr = min_feature_level(reflection.0, &mut level);
        accepted(hr, "ID3D12ShaderReflection::GetMinFeatureLevel");

        type GetThreadGroupSize =
            unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32, *mut u32) -> u32;
        let thread_group_size: GetThreadGroupSize = vtable(reflection.0, 20);
        let (mut x, mut y, mut z) = (0u32, 0u32, 0u32);
        let _total = thread_group_size(reflection.0, &mut x, &mut y, &mut z);
        let requires_flags: U64Method = vtable(reflection.0, 21);
        let _requires = requires_flags(reflection.0);

        if !constant_buffer.is_null() {
            type ChildGetDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
            type ChildByIndex = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
            type ChildByName = unsafe extern "system" fn(*mut c_void, *const i8) -> *mut c_void;
            let cb_get_desc: ChildGetDesc = vtable(constant_buffer, 0);
            let mut cb_desc = opaque_output::<8>();
            let hr = cb_get_desc(constant_buffer, cb_desc.as_mut_ptr().cast());
            accepted(hr, "ID3D12ShaderReflectionConstantBuffer::GetDesc");
            let cb_by_index: ChildByIndex = vtable(constant_buffer, 1);
            let variable0 = cb_by_index(constant_buffer, 0);
            let cb_by_name: ChildByName = vtable(constant_buffer, 2);
            let variable_named = cb_by_name(constant_buffer, c"value".as_ptr());
            let _ = variable0;
            let _ = variable_named;
        }
        let _ = named_buffer;

        if !variable.is_null() {
            type ChildGetDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
            type ChildNoArgs = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
            type InterfaceSlot = unsafe extern "system" fn(*mut c_void, u32) -> u32;
            let var_get_desc: ChildGetDesc = vtable(variable, 0);
            let mut var_desc = opaque_output::<16>();
            let hr = var_get_desc(variable, var_desc.as_mut_ptr().cast());
            accepted(hr, "ID3D12ShaderReflectionVariable::GetDesc");
            let get_type: ChildNoArgs = vtable(variable, 1);
            let variable_type = get_type(variable);
            let get_buffer: ChildNoArgs = vtable(variable, 2);
            let _buffer = get_buffer(variable);
            let interface_slot: InterfaceSlot = vtable(variable, 3);
            let _slot = interface_slot(variable, 0);

            if !variable_type.is_null() {
                type TypeGetDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
                type TypeByIndex = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
                type TypeByName = unsafe extern "system" fn(*mut c_void, *const i8) -> *mut c_void;
                type TypeName = unsafe extern "system" fn(*mut c_void, u32) -> *const i8;
                type TypeCompare = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
                type TypeNoArgs = unsafe extern "system" fn(*mut c_void) -> *mut c_void;
                type TypeCount = unsafe extern "system" fn(*mut c_void) -> u32;

                let type_get_desc: TypeGetDesc = vtable(variable_type, 0);
                let mut type_desc = opaque_output::<12>();
                let hr = type_get_desc(variable_type, type_desc.as_mut_ptr().cast());
                accepted(hr, "ID3D12ShaderReflectionType::GetDesc");
                let member_index: TypeByIndex = vtable(variable_type, 1);
                let _member = member_index(variable_type, 0);
                let member_name: TypeByName = vtable(variable_type, 2);
                let _member = member_name(variable_type, c"x".as_ptr());
                let member_type_name: TypeName = vtable(variable_type, 3);
                let _name = member_type_name(variable_type, 0);
                let is_equal: TypeCompare = vtable(variable_type, 4);
                let _hr = is_equal(variable_type, variable_type);
                let subtype: TypeNoArgs = vtable(variable_type, 5);
                let _subtype = subtype(variable_type);
                let base_class: TypeNoArgs = vtable(variable_type, 6);
                let _base = base_class(variable_type);
                let num_interfaces: TypeCount = vtable(variable_type, 7);
                let interface_count = num_interfaces(variable_type);
                let interface_by_index: TypeByIndex = vtable(variable_type, 8);
                let _interface = interface_by_index(
                    variable_type,
                    if interface_count == 0 {
                        0
                    } else {
                        interface_count - 1
                    },
                );
                let is_of_type: TypeCompare = vtable(variable_type, 9);
                let _hr = is_of_type(variable_type, variable_type);
                let implements_interface: TypeCompare = vtable(variable_type, 10);
                let _hr = implements_interface(variable_type, variable_type);
            }
        }
    }
}

#[test]
fn d3d12_library_function_and_parameter_reflection_entrypoints() {
    let source = b"export float4 main(float4 color : COLOR) : SV_Target { return color; }\n";
    let Some(bytecode) = compile_shader(source, ptr::null(), c"lib_5_0".as_ptr()) else {
        skip("D3DCompile lib_5_0 is unavailable");
        return;
    };
    let Some(library) = reflection_for(bytecode.0, &IID_D3D12_LIBRARY_REFLECTION, true) else {
        skip("ID3D12LibraryReflection creation is unavailable");
        return;
    };

    unsafe {
        type GetLibraryDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
        type GetFunctionByIndex = unsafe extern "system" fn(*mut c_void, i32) -> *mut c_void;
        let get_library_desc: GetLibraryDesc = vtable(library.0, 3);
        let mut library_desc = opaque_output::<8>();
        let hr = get_library_desc(library.0, library_desc.as_mut_ptr().cast());
        accepted(hr, "ID3D12LibraryReflection::GetDesc");
        let get_function: GetFunctionByIndex = vtable(library.0, 4);
        let function = get_function(library.0, 0);
        if function.is_null() {
            skip("ID3D12LibraryReflection::GetFunctionByIndex returned null");
            return;
        }

        type GetFunctionDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
        type ChildByIndex = unsafe extern "system" fn(*mut c_void, u32) -> *mut c_void;
        type ChildByName = unsafe extern "system" fn(*mut c_void, *const i8) -> *mut c_void;
        type GetBinding = unsafe extern "system" fn(*mut c_void, u32, *mut c_void) -> HResult;
        type GetBindingName =
            unsafe extern "system" fn(*mut c_void, *const i8, *mut c_void) -> HResult;
        type GetParameter = unsafe extern "system" fn(*mut c_void, i32) -> *mut c_void;

        let get_function_desc: GetFunctionDesc = vtable(function, 0);
        let mut function_desc = opaque_output::<64>();
        let hr = get_function_desc(function, function_desc.as_mut_ptr().cast());
        accepted(hr, "ID3D12FunctionReflection::GetDesc");

        let constant_by_index: ChildByIndex = vtable(function, 1);
        let _constant = constant_by_index(function, 0);
        let constant_by_name: ChildByName = vtable(function, 2);
        let _constant = constant_by_name(function, c"Params".as_ptr());

        let binding: GetBinding = vtable(function, 3);
        let mut binding_desc = opaque_output::<16>();
        let hr = binding(function, 0, binding_desc.as_mut_ptr().cast());
        accepted(hr, "ID3D12FunctionReflection::GetResourceBindingDesc");
        let variable_by_name: ChildByName = vtable(function, 4);
        let _variable = variable_by_name(function, c"color".as_ptr());
        let binding_by_name: GetBindingName = vtable(function, 5);
        let hr = binding_by_name(
            function,
            c"color".as_ptr(),
            binding_desc.as_mut_ptr().cast(),
        );
        accepted(hr, "ID3D12FunctionReflection::GetResourceBindingDescByName");

        let get_parameter: GetParameter = vtable(function, 6);
        for index in [0, -1] {
            let parameter = get_parameter(function, index);
            if !parameter.is_null() {
                type GetParameterDesc =
                    unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
                let get_desc: GetParameterDesc = vtable(parameter, 0);
                let mut parameter_desc = opaque_output::<16>();
                let hr = get_desc(parameter, parameter_desc.as_mut_ptr().cast());
                accepted(hr, "ID3D12FunctionParameterReflection::GetDesc");
            }
        }
    }
}
