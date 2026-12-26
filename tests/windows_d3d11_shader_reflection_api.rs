//! Native Direct3D 11 shader-reflection and compiler linking API coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d3d11_util::{Com, Module, blob_pointer, blob_size, compile, compile_library, resolve};
use winapi::Interface;
use winapi::ctypes::c_void;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11shader::*;
use winapi::um::d3dcommon::*;
use winapi::um::winnt::HRESULT;

const PIXEL_SOURCE: &str = concat!(
    "struct Material { float4 color; float factor; };\n",
    "cbuffer Params : register(b0) { Material material; float weights[2]; };\n",
    "Texture2D tex0 : register(t0);\n",
    "SamplerState samp0 : register(s0);\n",
    "float4 main(float2 uv : TEXCOORD0) : SV_TARGET {\n",
    "  return tex0.Sample(samp0, uv) * material.color * material.factor + weights[0];\n",
    "}\n",
);

const LIBRARY_SOURCE: &str = concat!(
    "cbuffer Params : register(b0) { float4 tint; };\n",
    "Texture2D tex0 : register(t0);\n",
    "SamplerState samp0 : register(s0);\n",
    "export float4 shade(float2 uv : TEXCOORD0) : SV_TARGET {\n",
    "  return tex0.Sample(samp0, uv) * tint;\n",
    "}\n",
);

fn compiler_proc(name: &'static [u8]) -> Option<*mut c_void> {
    Module::load("d3dcompiler_47.dll")
        .or_else(|| Module::load("d3dcompiler_43.dll"))
        .and_then(|module| module.proc(name))
}

type ReflectFn = unsafe extern "system" fn(
    *const c_void,
    usize,
    *const winapi::shared::guiddef::GUID,
    *mut *mut c_void,
) -> HRESULT;

fn reflect<T: Interface>(data: *const c_void, size: usize, entry: &'static [u8]) -> Option<Com<T>> {
    let address = compiler_proc(entry)?;
    let reflect: ReflectFn = resolve(address);
    let mut result: *mut c_void = ptr::null_mut();
    let hr = unsafe { reflect(data, size, &T::uuidof(), &mut result) };
    (hr == S_OK && !result.is_null()).then_some(Com(result.cast()))
}

fn shader_reflection(blob: *mut ID3DBlob) -> Option<Com<ID3D11ShaderReflection>> {
    reflect(blob_pointer(blob), blob_size(blob), b"D3DReflect\0")
}

fn library_reflection(blob: *mut ID3DBlob) -> Option<Com<ID3D11LibraryReflection>> {
    reflect(blob_pointer(blob), blob_size(blob), b"D3DReflectLibrary\0")
}

#[test]
fn d3d11_shader_reflection_variable_type_and_binding_surface() {
    let Some(blob) = compile(PIXEL_SOURCE, b"main\0", b"ps_4_0\0") else {
        native::d3d11_util::skip("the shader compiler is unavailable");
        return;
    };
    let Some(reflection) = shader_reflection(blob.0) else {
        native::d3d11_util::skip("shader reflection is unavailable");
        return;
    };
    unsafe {
        let mut desc: D3D11_SHADER_DESC = zeroed();
        assert_eq!((*reflection.0).GetDesc(&mut desc), S_OK);
        let _mov = (*reflection.0).GetMovInstructionCount();
        let _movc = (*reflection.0).GetMovcInstructionCount();
        let _conversion = (*reflection.0).GetConversionInstructionCount();
        let _bitwise = (*reflection.0).GetBitwiseInstructionCount();
        let _primitive = (*reflection.0).GetGSInputPrimitive();
        assert_eq!((*reflection.0).IsSampleFrequencyShader(), 0);
        assert_eq!((*reflection.0).GetNumInterfaceSlots(), 0);
        let mut level = 0;
        assert_eq!((*reflection.0).GetMinFeatureLevel(&mut level), S_OK);
        assert!(level != 0);
        let mut x = usize::MAX as u32;
        let mut y = 0;
        let mut z = 0;
        let _size = (*reflection.0).GetThreadGroupSize(&mut x, &mut y, &mut z);
        assert_eq!((*reflection.0).GetRequiresFlags(), 0);

        for index in 0..desc.InputParameters {
            let mut parameter: D3D11_SIGNATURE_PARAMETER_DESC = zeroed();
            assert_eq!(
                (*reflection.0).GetInputParameterDesc(index, &mut parameter),
                S_OK
            );
        }
        for index in 0..desc.OutputParameters {
            let mut parameter: D3D11_SIGNATURE_PARAMETER_DESC = zeroed();
            assert_eq!(
                (*reflection.0).GetOutputParameterDesc(index, &mut parameter),
                S_OK
            );
        }
        let mut patch: D3D11_SIGNATURE_PARAMETER_DESC = zeroed();
        let _patch_hr = (*reflection.0).GetPatchConstantParameterDesc(0, &mut patch);

        assert!(
            !(*reflection.0)
                .GetConstantBufferByName(c"Params".as_ptr())
                .is_null()
        );
        assert!(
            !(*reflection.0)
                .GetVariableByName(c"material".as_ptr())
                .is_null()
        );
        let mut bind: D3D11_SHADER_INPUT_BIND_DESC = zeroed();
        assert_eq!((*reflection.0).GetResourceBindingDesc(0, &mut bind), S_OK);
        assert_eq!(
            (*reflection.0).GetResourceBindingDescByName(c"tex0".as_ptr(), &mut bind),
            S_OK
        );

        let cbuffer = (*reflection.0).GetConstantBufferByIndex(0);
        assert!(!cbuffer.is_null());
        let variable = (*cbuffer).GetVariableByName(c"material".as_ptr());
        assert!(!variable.is_null());
        let mut variable_desc: D3D11_SHADER_VARIABLE_DESC = zeroed();
        assert_eq!((*variable).GetDesc(&mut variable_desc), S_OK);
        assert_eq!((*variable).GetBuffer(), cbuffer);
        let _slot = (*variable).GetInterfaceSlot(0);

        let ty = (*variable).GetType();
        assert!(!ty.is_null());
        let mut type_desc: D3D11_SHADER_TYPE_DESC = zeroed();
        assert_eq!((*ty).GetDesc(&mut type_desc), S_OK);
        assert!(type_desc.Members >= 2);
        let member0 = (*ty).GetMemberTypeByIndex(0);
        assert!(!member0.is_null());
        assert!(!(*ty).GetMemberTypeByName(c"color".as_ptr()).is_null());
        assert!(!(*ty).GetMemberTypeName(0).is_null());
        assert_eq!((*ty).IsEqual(ty), S_OK);
        assert_eq!((*ty).IsOfType(ty), S_OK);
        let _implements = (*ty).ImplementsInterface(ty);
        let _base = (*ty).GetBaseClass();
        assert_eq!((*ty).GetNumInterfaces(), 0);
        let _interface = (*ty).GetInterfaceByIndex(0);

        let array_variable = (*cbuffer).GetVariableByName(c"weights".as_ptr());
        assert!(!array_variable.is_null());
        let array_type = (*array_variable).GetType();
        assert!(!array_type.is_null());
        let _subtype = (*array_type).GetSubType();
    }
}

#[test]
fn d3d11_library_function_and_parameter_reflection() {
    let Some(blob) = compile_library(LIBRARY_SOURCE, b"lib_5_0\0") else {
        native::d3d11_util::skip("library shader compilation is unavailable");
        return;
    };
    let Some(library) = library_reflection(blob.0) else {
        native::d3d11_util::skip("library reflection is unavailable");
        return;
    };
    unsafe {
        let mut desc: D3D11_LIBRARY_DESC = zeroed();
        assert_eq!((*library.0).GetDesc(&mut desc), S_OK);
        assert!(desc.FunctionCount >= 1);
        let function = (*library.0).GetFunctionByIndex(0);
        assert!(!function.is_null());
        let mut function_desc: D3D11_FUNCTION_DESC = zeroed();
        assert_eq!((*function).GetDesc(&mut function_desc), S_OK);
        assert!(!(*function).GetConstantBufferByIndex(0).is_null());
        let _named_buffer = (*function).GetConstantBufferByName(c"Params".as_ptr());
        let mut bind: D3D11_SHADER_INPUT_BIND_DESC = zeroed();
        let _bind_hr = (*function).GetResourceBindingDesc(0, &mut bind);
        let _named_bind_hr = (*function).GetResourceBindingDescByName(c"tex0".as_ptr(), &mut bind);
        let _variable = (*function).GetVariableByName(c"tint".as_ptr());
        let parameter = (*function).GetFunctionParameter(0);
        if !parameter.is_null() {
            let mut parameter_desc: D3D11_PARAMETER_DESC = zeroed();
            assert_eq!((*parameter).GetDesc(&mut parameter_desc), S_OK);
        }
        let return_parameter = (*function).GetFunctionParameter(D3D_RETURN_PARAMETER_INDEX);
        if !return_parameter.is_null() {
            let mut parameter_desc: D3D11_PARAMETER_DESC = zeroed();
            assert_eq!((*return_parameter).GetDesc(&mut parameter_desc), S_OK);
        }
    }
}

const LINK_LIBRARY_SOURCE: &str = "export float4 xyz1(float3 v) { return float4(v, 1.0); }\n";

type CreateLinkerFn = unsafe extern "system" fn(*mut *mut ID3D11Linker) -> HRESULT;
type LoadModuleFn =
    unsafe extern "system" fn(*const c_void, usize, *mut *mut ID3D11Module) -> HRESULT;
type CreateGraphFn =
    unsafe extern "system" fn(u32, *mut *mut ID3D11FunctionLinkingGraph) -> HRESULT;

fn parameter_desc(
    name: *const i8,
    semantic: *const i8,
    columns: u32,
    interpolation: D3D_INTERPOLATION_MODE,
    flags: D3D_PARAMETER_FLAGS,
) -> D3D11_PARAMETER_DESC {
    D3D11_PARAMETER_DESC {
        Name: name,
        SemanticName: semantic,
        Type: D3D_SVT_FLOAT,
        Class: D3D_SVC_VECTOR,
        Rows: 1,
        Columns: columns,
        InterpolationMode: interpolation,
        Flags: flags,
        FirstInRegister: 0,
        FirstInComponent: 0,
        FirstOutRegister: 0,
        FirstOutComponent: 0,
    }
}

#[test]
fn d3d11_linker_module_instance_and_function_linking_graph() {
    let Some(blob) = compile_library(LINK_LIBRARY_SOURCE, b"lib_5_0\0") else {
        native::d3d11_util::skip("link library compilation is unavailable");
        return;
    };
    unsafe {
        let Some(load_address) = compiler_proc(b"D3DLoadModule\0") else {
            native::d3d11_util::skip("D3DLoadModule is unavailable");
            return;
        };
        let load_module: LoadModuleFn = resolve(load_address);
        let mut module = Com::<ID3D11Module>::null();
        assert_eq!(
            load_module(blob_pointer(blob.0), blob_size(blob.0), module.as_mut_ptr()),
            S_OK
        );
        assert!(!module.is_null());

        let mut library_instance = Com::<ID3D11ModuleInstance>::null();
        assert_eq!(
            (*module.0).CreateInstance(ptr::null(), library_instance.as_mut_ptr()),
            S_OK
        );
        assert!(!library_instance.is_null());

        let instance = library_instance.0;
        let _hr = (*instance).BindConstantBuffer(0, 0, 0);
        let _hr = (*instance).BindConstantBufferByName(c"Params".as_ptr(), 0, 0);
        let _hr = (*instance).BindResource(0, 0, 1);
        let _hr = (*instance).BindResourceByName(c"tex0".as_ptr(), 0, 1);
        let _hr = (*instance).BindSampler(0, 0, 1);
        let _hr = (*instance).BindSamplerByName(c"samp0".as_ptr(), 0, 1);
        let _hr = (*instance).BindUnorderedAccessView(0, 0, 1);
        let _hr = (*instance).BindUnorderedAccessViewByName(c"uav0".as_ptr(), 0, 1);
        let _hr = (*instance).BindResourceAsUnorderedAccessView(0, 0, 1);
        let _hr = (*instance).BindResourceAsUnorderedAccessViewByName(c"tex0".as_ptr(), 0, 1);

        let Some(linker_address) = compiler_proc(b"D3DCreateLinker\0") else {
            native::d3d11_util::skip("D3DCreateLinker is unavailable");
            return;
        };
        let create_linker: CreateLinkerFn = resolve(linker_address);
        let mut linker = Com::<ID3D11Linker>::null();
        assert_eq!(create_linker(linker.as_mut_ptr()), S_OK);
        assert!(!linker.is_null());
        assert_eq!((*linker.0).UseLibrary(library_instance.0), S_OK);
        let _clip_hr = (*linker.0).AddClipPlaneFromCBuffer(0, 0);

        let Some(graph_address) = compiler_proc(b"D3DCreateFunctionLinkingGraph\0") else {
            native::d3d11_util::skip("D3DCreateFunctionLinkingGraph is unavailable");
            return;
        };
        let create_graph: CreateGraphFn = resolve(graph_address);
        let mut graph = Com::<ID3D11FunctionLinkingGraph>::null();
        assert_eq!(create_graph(0, graph.as_mut_ptr()), S_OK);
        assert!(!graph.is_null());

        let input = [parameter_desc(
            c"inputPos".as_ptr(),
            c"POSITION0".as_ptr(),
            3,
            D3D_INTERPOLATION_LINEAR,
            D3D_PF_IN,
        )];
        let mut input_node = Com::<ID3D11LinkingNode>::null();
        assert_eq!(
            (*graph.0).SetInputSignature(input.as_ptr(), 1, input_node.as_mut_ptr()),
            S_OK
        );
        let mut call_node = Com::<ID3D11LinkingNode>::null();
        assert_eq!(
            (*graph.0).CallFunction(
                ptr::null(),
                module.0,
                c"xyz1".as_ptr(),
                call_node.as_mut_ptr()
            ),
            S_OK
        );
        assert_eq!((*graph.0).PassValue(input_node.0, 0, call_node.0, 0), S_OK);
        let output = [parameter_desc(
            ptr::null(),
            c"SV_POSITION".as_ptr(),
            4,
            D3D_INTERPOLATION_UNDEFINED,
            D3D_PF_OUT,
        )];
        let mut output_node = Com::<ID3D11LinkingNode>::null();
        assert_eq!(
            (*graph.0).SetOutputSignature(output.as_ptr(), 1, output_node.as_mut_ptr()),
            S_OK
        );
        assert_eq!(
            (*graph.0).PassValueWithSwizzle(
                call_node.0,
                D3D_RETURN_PARAMETER_INDEX,
                c"xyzw".as_ptr(),
                output_node.0,
                0,
                c"xyzw".as_ptr(),
            ),
            S_OK
        );

        let mut graph_instance = Com::<ID3D11ModuleInstance>::null();
        let mut graph_errors = Com::<ID3DBlob>::null();
        assert_eq!(
            (*graph.0).CreateModuleInstance(graph_instance.as_mut_ptr(), graph_errors.as_mut_ptr()),
            S_OK
        );
        assert!(!graph_instance.is_null());
        let mut last_error = Com::<ID3DBlob>::null();
        let _error_hr = (*graph.0).GetLastError(last_error.as_mut_ptr());
        let mut hlsl = Com::<ID3DBlob>::null();
        assert_eq!((*graph.0).GenerateHlsl(0, hlsl.as_mut_ptr()), S_OK);
        assert!(!hlsl.is_null());

        let mut shader = Com::<ID3DBlob>::null();
        let mut link_errors = Com::<ID3DBlob>::null();
        let link_hr = (*linker.0).Link(
            graph_instance.0,
            c"main".as_ptr(),
            c"vs_5_0".as_ptr(),
            0,
            shader.as_mut_ptr(),
            link_errors.as_mut_ptr(),
        );
        assert_eq!(link_hr, S_OK);
        assert!(!shader.is_null());
    }
}
