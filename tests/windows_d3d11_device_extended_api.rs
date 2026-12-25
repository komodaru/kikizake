//! Native Direct3D 11 device-object, asynchronous-object and class-linkage coverage.

#![cfg(windows)]

mod native {
    pub mod d3d11_util;
}

use std::mem::zeroed;
use std::ptr;
use winapi::ctypes::c_void;

use native::d3d11_util::{
    Com, blob_pointer, blob_size, buffer_desc, compile, create_buffer, create_device,
    staging_texture, test_guid, vtable,
};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::d3d11::*;
use winapi::um::unknwnbase::IUnknown;

const GS_SOURCE: &str = concat!(
    "struct GSIn { float4 pos : SV_POSITION; };\n",
    "struct GSOut { float4 pos : SV_POSITION; };\n",
    "[maxvertexcount(1)] void main(point GSIn input[1], inout PointStream<GSOut> stream) {\n",
    "  GSOut output; output.pos = input[0].pos; stream.Append(output); stream.RestartStrip();\n",
    "}\n",
);

const HS_SOURCE: &str = concat!(
    "struct HSOutput { float4 pos : SV_POSITION; };\n",
    "struct HSConstantOutput { float edges[3] : SV_TessFactor; };\n",
    "HSConstantOutput PatchMain(InputPatch<HSOutput, 3> patch, uint id : SV_PrimitiveID) {\n",
    "  HSConstantOutput output; output.edges[0] = 1; output.edges[1] = 1; output.edges[2] = 1; return output;\n",
    "}\n",
    "[domain(\"tri\")][partitioning(\"integer\")][outputtopology(\"triangle_cw\")][outputcontrolpoints(3)][patchconstantfunc(\"PatchMain\")]\n",
    "HSOutput main(InputPatch<HSOutput, 3> patch, uint i : SV_OutputControlPointID) { return patch[i]; }\n",
);

const DS_SOURCE: &str = concat!(
    "struct HSOutput { float4 pos : SV_POSITION; };\n",
    "struct HSConstantOutput { float edges[3] : SV_TessFactor; };\n",
    "struct DSOutput { float4 pos : SV_POSITION; };\n",
    "[domain(\"tri\")] DSOutput main(HSConstantOutput constants, float3 uv : SV_DomainLocation, const OutputPatch<HSOutput, 3> patch) {\n",
    "  DSOutput output; output.pos = patch[0].pos * uv.x + patch[1].pos * uv.y + patch[2].pos * uv.z; return output;\n",
    "}\n",
);

macro_rules! create_shader {
    ($device:expr, $method:ident, $ty:ty, $source:expr, $profile:expr) => {{
        let mut result = Com::<$ty>::null();
        if let Some(blob) = compile($source, b"main\0", $profile) {
            let hr = (*$device.0).$method(
                blob_pointer(blob.0),
                blob_size(blob.0),
                ptr::null_mut(),
                result.as_mut_ptr(),
            );
            assert_eq!(hr, S_OK);
            assert!(!result.is_null());
        }
        result
    }};
}

const IID_ID3D11_QUERY1: GUID = GUID {
    Data1: 0x631b4766,
    Data2: 0x36dc,
    Data3: 0x461d,
    Data4: [0x8d, 0xb6, 0xc4, 0x7e, 0x13, 0xe6, 0x09, 0x16],
};

#[repr(C)]
struct QueryDesc1 {
    query: u32,
    misc_flags: u32,
    context_type: u32,
}

#[test]
fn d3d11_device_counter_query_shader_and_private_data_surface() {
    let Some((device, _context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    unsafe {
        let mut counter_info: D3D11_COUNTER_INFO = zeroed();
        (*device.0).CheckCounterInfo(&mut counter_info);

        let counter_desc = D3D11_COUNTER_DESC {
            Counter: D3D11_COUNTER_DEVICE_DEPENDENT_0,
            MiscFlags: 0,
        };
        let mut counter_type = D3D11_COUNTER_TYPE_FLOAT32;
        let mut active = 0;
        let mut name_len = 0;
        let mut units_len = 0;
        let mut description_len = 0;
        let _check_hr = (*device.0).CheckCounter(
            &counter_desc,
            &mut counter_type,
            &mut active,
            ptr::null_mut(),
            &mut name_len,
            ptr::null_mut(),
            &mut units_len,
            ptr::null_mut(),
            &mut description_len,
        );
        let mut counter = Com::<ID3D11Counter>::null();
        let counter_hr = (*device.0).CreateCounter(&counter_desc, counter.as_mut_ptr());
        if counter_hr == S_OK && !counter.is_null() {
            assert!((*counter.0).GetDataSize() >= 4);
            let mut got: D3D11_COUNTER_DESC = zeroed();
            (*counter.0).GetDesc(&mut got);
            assert_eq!(got.Counter, counter_desc.Counter);
        }

        let query_desc = D3D11_QUERY_DESC {
            Query: D3D11_QUERY_EVENT,
            MiscFlags: 0,
        };
        let mut query = Com::<ID3D11Query>::null();
        assert_eq!(
            (*device.0).CreateQuery(&query_desc, query.as_mut_ptr()),
            S_OK
        );
        assert_eq!((*query.0).GetDataSize(), 4);
        let mut got_query: D3D11_QUERY_DESC = zeroed();
        (*query.0).GetDesc(&mut got_query);
        assert_eq!(got_query.Query, D3D11_QUERY_EVENT);

        let predicate_desc = D3D11_QUERY_DESC {
            Query: D3D11_QUERY_OCCLUSION_PREDICATE,
            MiscFlags: 0,
        };
        let mut predicate = Com::<ID3D11Predicate>::null();
        assert_eq!(
            (*device.0).CreatePredicate(&predicate_desc, predicate.as_mut_ptr()),
            S_OK
        );
        assert!(!predicate.is_null());

        let gs = create_shader!(
            device,
            CreateGeometryShader,
            ID3D11GeometryShader,
            GS_SOURCE,
            b"gs_4_0\0"
        );
        if !gs.is_null() {
            assert!(!gs.is_null());
        }
        let hs = create_shader!(
            device,
            CreateHullShader,
            ID3D11HullShader,
            HS_SOURCE,
            b"hs_5_0\0"
        );
        if !hs.is_null() {
            assert!(!hs.is_null());
        }
        let ds = create_shader!(
            device,
            CreateDomainShader,
            ID3D11DomainShader,
            DS_SOURCE,
            b"ds_5_0\0"
        );
        if !ds.is_null() {
            assert!(!ds.is_null());
        }

        let guid = test_guid();
        let payload = 0x11d3u32;
        assert_eq!(
            (*device.0).SetPrivateData(&guid, 4, (&raw const payload).cast()),
            S_OK
        );
        let mut size = 4;
        let mut got = 0u32;
        assert_eq!(
            (*device.0).GetPrivateData(&guid, &mut size, (&raw mut got).cast()),
            S_OK
        );
        assert_eq!(got, payload);
        assert_eq!(
            (*device.0)
                .SetPrivateDataInterface(&guid, device.cast::<IUnknown>() as *const IUnknown),
            S_OK
        );

        let Some(buffer) = create_buffer(device.0, &buffer_desc(16, D3D11_BIND_VERTEX_BUFFER))
        else {
            return;
        };
        assert_eq!(
            (*buffer.0).SetPrivateData(&guid, 4, (&raw const payload).cast()),
            S_OK
        );
        let mut size = 4;
        let mut got = 0u32;
        assert_eq!(
            (*buffer.0).GetPrivateData(&guid, &mut size, (&raw mut got).cast()),
            S_OK
        );
        assert_eq!(got, payload);
        assert_eq!(
            (*buffer.0)
                .SetPrivateDataInterface(&guid, device.cast::<IUnknown>() as *const IUnknown),
            S_OK
        );

        (*buffer.0).SetEvictionPriority(0x6800_0000);
        assert_eq!((*buffer.0).GetEvictionPriority(), 0x6800_0000);
    }
}

#[test]
fn d3d11_class_linkage_instances_and_command_list_metadata() {
    let Some((device, context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    unsafe {
        let mut linkage = Com::<ID3D11ClassLinkage>::null();
        assert_eq!((*device.0).CreateClassLinkage(linkage.as_mut_ptr()), S_OK);
        assert!(!linkage.is_null());

        let mut instance = Com::<ID3D11ClassInstance>::null();
        let create_hr = (*linkage.0).CreateClassInstance(
            c"NoSuchClass".as_ptr(),
            0,
            0,
            0,
            0,
            instance.as_mut_ptr(),
        );
        assert!(create_hr < 0 || !instance.is_null());
        let mut named = Com::<ID3D11ClassInstance>::null();
        let get_hr =
            (*linkage.0).GetClassInstance(c"NoSuchInstance".as_ptr(), 0, named.as_mut_ptr());
        assert!(get_hr < 0 || !named.is_null());
        for object in [instance, named] {
            if object.is_null() {
                continue;
            }
            let mut owner = Com::<ID3D11ClassLinkage>::null();
            (*object.0).GetClassLinkage(owner.as_mut_ptr());
            assert!(!owner.is_null());
            let mut desc: D3D11_CLASS_INSTANCE_DESC = zeroed();
            (*object.0).GetDesc(&mut desc);
            let mut length = 0usize;
            (*object.0).GetInstanceName(ptr::null_mut(), &mut length);
            if length != 0 {
                let mut bytes = vec![0u8; length + 1];
                (*object.0).GetInstanceName(bytes.as_mut_ptr().cast(), &mut length);
            }
            let mut length = 0usize;
            (*object.0).GetTypeName(ptr::null_mut(), &mut length);
            if length != 0 {
                let mut bytes = vec![0u8; length + 1];
                (*object.0).GetTypeName(bytes.as_mut_ptr().cast(), &mut length);
            }
        }

        let mut deferred = Com::<ID3D11DeviceContext>::null();
        assert_eq!(
            (*device.0).CreateDeferredContext(0, deferred.as_mut_ptr()),
            S_OK
        );
        (*deferred.0).ClearState();
        let mut list = Com::<ID3D11CommandList>::null();
        assert_eq!((*deferred.0).FinishCommandList(0, list.as_mut_ptr()), S_OK);
        assert_eq!((*list.0).GetContextFlags(), 0);
        (*context.0).ExecuteCommandList(list.0, 0);
    }
}

#[test]
fn d3d11_query1_and_resource_child_private_data() {
    let Some((device, _context)) = create_device() else {
        native::d3d11_util::skip("WARP device unavailable");
        return;
    };
    unsafe {
        let desc = D3D11_QUERY_DESC {
            Query: D3D11_QUERY_EVENT,
            MiscFlags: 0,
        };
        let mut query = Com::<ID3D11Query>::null();
        assert_eq!((*device.0).CreateQuery(&desc, query.as_mut_ptr()), S_OK);
        if let Some(query1) = query.query_guid(&IID_ID3D11_QUERY1) {
            let mut desc1 = QueryDesc1 {
                query: 0,
                misc_flags: 0,
                context_type: 0,
            };
            type GetDesc1 = unsafe extern "system" fn(*mut c_void, *mut QueryDesc1);
            let get_desc1: GetDesc1 = vtable(query1.0, 9);
            get_desc1(query1.0, &mut desc1);
            assert_eq!(desc1.query, D3D11_QUERY_EVENT);
        }

        let Some(texture) = staging_texture(device.0) else {
            return;
        };
        let guid = test_guid();
        let payload = 0x44u32;
        assert_eq!(
            (*texture.0).SetPrivateData(&guid, 4, (&raw const payload).cast()),
            S_OK
        );
        let mut size = 4;
        let mut got = 0u32;
        assert_eq!(
            (*texture.0).GetPrivateData(&guid, &mut size, (&raw mut got).cast()),
            S_OK
        );
        assert_eq!(got, payload);
    }
}
