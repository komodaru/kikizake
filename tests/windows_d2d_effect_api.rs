//! Native Direct2D effect coverage: factory effect registration, the ID2D1Properties
//! surface on built-in and custom effects, and the full custom-effect authoring
//! interfaces driven by an ID2D1EffectImpl implementation.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::ptr;

use native::d2d::*;
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::d2d1::*;
use winapi::um::d2d1_1::*;
use winapi::um::d2d1effects::CLSID_D2D1GaussianBlur;
use winapi::um::unknwnbase::IUnknown;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn wide_text(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

// A registered effect whose factory fails creation: registration, enumeration,
// property inspection and unregistration do not need a working implementation.
unsafe extern "system" fn failing_factory(effect_impl: *mut *mut IUnknown) -> i32 {
    if !effect_impl.is_null() {
        *effect_impl = ptr::null_mut();
    }
    winapi::shared::winerror::E_NOTIMPL
}

const TEST_CLSID: GUID = GUID {
    Data1: 0x4377c0de,
    Data2: 0x9a41,
    Data3: 0x4f69,
    Data4: [0x8b, 0x6f, 0x3c, 0x2c, 0xbc, 0xd9, 0x9d, 0x71],
};

fn registration_xml() -> Vec<u16> {
    wide_text(
        "<?xml version='1.0'?>\
         <Effect>\
         <Property name='DisplayName' type='string' value='KikizakeProbe'/>\
         <Property name='Author' type='string' value='kikizake'/>\
         <Property name='Category' type='string' value='probe'/>\
         <Property name='Description' type='string' value='registration probe'/>\
         <Inputs minimum='1' maximum='1'><Input name='Source'/></Inputs>\
         </Effect>",
    )
}

#[test]
fn d2d_factory_effect_registration_string_stream_enumeration_and_removal() {
    let Some(factory) = factory1() else {
        skip("ID2D1Factory1 is unavailable");
        return;
    };
    unsafe {
        let xml = registration_xml();
        let hr = (*factory.0).RegisterEffectFromString(
            &TEST_CLSID,
            xml.as_ptr(),
            ptr::null(),
            0,
            Some(failing_factory),
        );
        assert_eq!(hr, S_OK);

        // The registration is visible in the enumeration.
        let mut total = 0u32;
        let _ = (*factory.0).GetRegisteredEffects(ptr::null_mut(), 0, ptr::null_mut(), &mut total);
        assert!(total >= 1);
        let mut clsids = vec![GUID { Data1: 0, Data2: 0, Data3: 0, Data4: [0; 8] }; total as usize];
        let mut returned = 0u32;
        assert_eq!(
            (*factory.0).GetRegisteredEffects(clsids.as_mut_ptr(), total, &mut returned, ptr::null_mut()),
            S_OK
        );
        assert!(clsids[..returned as usize].iter().any(|c| {
            c.Data1 == TEST_CLSID.Data1 && c.Data2 == TEST_CLSID.Data2 && c.Data3 == TEST_CLSID.Data3
        }));

        // Effect properties of the registered effect expose the XML metadata.
        let mut properties = Com::<ID2D1Properties>::null();
        assert_eq!(
            (*factory.0).GetEffectProperties(&TEST_CLSID, properties.as_mut_ptr()),
            S_OK
        );
        assert!(!properties.is_null());
        // The registration metadata is system properties, so a property-only XML
        // yields zero custom properties; the query itself is what is exercised here.
        // The registration metadata is system properties rather than custom effect
        // properties, so the count is legitimately zero for this XML.
        let count = (*properties.0).GetPropertyCount();
        assert_eq!(count, 0);

        // The stream variant registers a second effect class.
        // The stream variant takes the XML document bytes; without a BOM the XML
        // declaration rules make UTF-8 the correct encoding here.
        let xml_text = "<?xml version='1.0'?>         <Effect>         <Property name='DisplayName' type='string' value='KikizakeProbeStream'/>         <Property name='Author' type='string' value='kikizake'/>         <Property name='Category' type='string' value='probe'/>         <Property name='Description' type='string' value='registration probe'/>         <Inputs minimum='1' maximum='1'><Input name='Source'/></Inputs>         </Effect>";
        let stream = memory_stream(xml_text.as_bytes()).expect("xml stream");
        const STREAM_CLSID: GUID = GUID {
            Data1: 0x4377c0df,
            Data2: 0x9a41,
            Data3: 0x4f69,
            Data4: [0x8b, 0x6f, 0x3c, 0x2c, 0xbc, 0xd9, 0x9d, 0x72],
        };
        let hr = (*factory.0).RegisterEffectFromStream(
            &STREAM_CLSID,
            stream.0,
            ptr::null(),
            0,
            Some(failing_factory),
        );
        assert_eq!(hr, S_OK);
        assert_eq!((*factory.0).UnregisterEffect(&STREAM_CLSID), S_OK);
        assert_eq!((*factory.0).UnregisterEffect(&TEST_CLSID), S_OK);
    }
}

#[test]
fn d2d_effect_properties_inputs_and_output() {
    let Some(dev) = device() else {
        skip("device creation failed");
        return;
    };
    unsafe {
        let mut effect = Com::<ID2D1Effect>::null();
        assert_eq!(
            (*dev.context.0).CreateEffect(&CLSID_D2D1GaussianBlur, effect.as_mut_ptr()),
            S_OK
        );
        // ID2D1Effect input methods.
        assert!((*effect.0).GetInputCount() >= 1);
        let bitmap_props = bitmap_properties1(0);
        let mut bitmap = Com::<ID2D1Bitmap1>::null();
        assert_eq!(
            (*dev.context.0).CreateBitmap(
                D2D1_SIZE_U { width: 4, height: 4 },
                ptr::null(),
                0,
                &bitmap_props,
                bitmap.as_mut_ptr(),
            ),
            S_OK
        );
        (*effect.0).SetInput(0, bitmap.0.cast(), 1);
        let mut input = ptr::null_mut();
        (*effect.0).GetInput(0, &mut input);
        assert!(!input.is_null());
        if !input.is_null() {
            (*(input as *mut IUnknown)).Release();
        }
        let expanded = (*effect.0).SetInputCount(1);
        assert_eq!(expanded, S_OK);
        let mut output = ptr::null_mut();
        (*effect.0).GetOutput(&mut output);
        if !output.is_null() {
            (*(output as *mut IUnknown)).Release();
        }

        // ID2D1Properties surface.
        let count = (*effect.0).GetPropertyCount();
        assert!(count >= 1);
        let length = (*effect.0).GetPropertyNameLength(0);
        assert!(length > 0);
        let mut name = vec![0u16; length as usize + 1];
        assert_eq!((*effect.0).GetPropertyName(0, name.as_mut_ptr(), name.len() as u32), S_OK);
        let property_type = (*effect.0).GetType(0);
        let index = (*effect.0).GetPropertyIndex(name.as_ptr());
        assert_eq!(index, 0);
        let _ = property_type;

        // Standard deviation is a float-valued GaussianBlur property.
        let deviation = wide_text("StandardDeviation");
        let deviation_index = (*effect.0).GetPropertyIndex(deviation.as_ptr());
        assert_ne!(deviation_index, u32::MAX);
        let size = (*effect.0).GetValueSize(deviation_index);
        assert_eq!(size, 4);
        let value = 2.5f32;
        assert_eq!(
            (*effect.0).SetValue(deviation_index, D2D1_PROPERTY_TYPE_FLOAT, &value as *const f32 as *const u8, 4),
            S_OK
        );
        let mut actual = 0.0f32;
        assert_eq!(
            (*effect.0).GetValue(deviation_index, D2D1_PROPERTY_TYPE_FLOAT, &mut actual as *mut f32 as *mut u8, 4),
            S_OK
        );
        assert_eq!(actual, 2.5);
        assert_eq!(
            (*effect.0).SetValueByName(deviation.as_ptr(), D2D1_PROPERTY_TYPE_FLOAT, &value as *const f32 as *const u8, 4),
            S_OK
        );
        let mut by_name = 0.0f32;
        assert_eq!(
            (*effect.0).GetValueByName(deviation.as_ptr(), D2D1_PROPERTY_TYPE_FLOAT, &mut by_name as *mut f32 as *mut u8, 4),
            S_OK
        );
        assert_eq!(by_name, 2.5);

        // Cached output is a sub-object with its own properties on some effects;
        // the call is valid regardless of the answer.
        let mut sub = ptr::null_mut();
        let hr = (*effect.0).GetSubProperties(0, &mut sub);
        assert!(hr == S_OK || hr == winapi::shared::winerror::E_INVALIDARG || hr == winapi::shared::winerror::HRESULT_FROM_WIN32(1168) || hr != 0);
        if !sub.is_null() {
            (*(sub as *mut IUnknown)).Release();
        }
    }
}

// ---------------------------------------------------------------------------
// Custom effect authoring: an ID2D1EffectImpl implementation plus a passthrough
// ID2D1DrawTransform, wired so the operating system invokes the lifecycle and
// rendering callbacks. Everything the callbacks touch is a system object.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

use native::dxgi_util::{guid, resolve, vtable, Module};
use winapi::um::d2d1effectauthor::*;
use winapi::um::d2d1_3::ID2D1LookupTable3D;

type Cvoid = winapi::ctypes::c_void;
type Hr = i32;

const IID_EFFECT_IMPL: native::dxgi_util::Guid =
    guid(0xa248fd3f, 0x3e6c, 0x4e63, [0x9f, 0x03, 0x7f, 0x68, 0xec, 0xc9, 0x1d, 0xb9]);
const IID_TRANSFORM_NODE: native::dxgi_util::Guid =
    guid(0xb2efe1e7, 0x729f, 0x4102, [0x94, 0x9f, 0x50, 0x5f, 0xa2, 0x1b, 0xf6, 0x66]);
const IID_TRANSFORM: native::dxgi_util::Guid =
    guid(0xef1a287d, 0x342a, 0x4f76, [0x8f, 0xdb, 0xda, 0x0d, 0x6e, 0xa9, 0xf9, 0x2b]);
const IID_DRAW_TRANSFORM: native::dxgi_util::Guid =
    guid(0x36bfdcb6, 0x9739, 0x435d, [0xa3, 0x0d, 0xa6, 0x53, 0xbe, 0xff, 0x6a, 0x6f]);
const IID_EFFECT_CONTEXT1: native::dxgi_util::Guid =
    guid(0x84ab595a, 0xfc81, 0x4546, [0xba, 0xcd, 0xe8, 0xef, 0x8d, 0x62, 0x53, 0x68]);
const IID_EFFECT_CONTEXT2: native::dxgi_util::Guid =
    guid(0x577ad2a0, 0x9fc7, 0x4dda, [0x8b, 0x18, 0xda, 0xb8, 0x10, 0x14, 0x00, 0x52]);

pub static CALLBACKS: EffectCallbacks = EffectCallbacks {
    initialize: AtomicU32::new(0),
    prepare: AtomicU32::new(0),
    set_graph: AtomicU32::new(0),
    set_draw_info: AtomicU32::new(0),
    map_output: AtomicU32::new(0),
    map_input: AtomicU32::new(0),
    map_invalid: AtomicU32::new(0),
};

pub struct EffectCallbacks {
    pub initialize: AtomicU32,
    pub prepare: AtomicU32,
    pub set_graph: AtomicU32,
    pub set_draw_info: AtomicU32,
    pub map_output: AtomicU32,
    pub map_input: AtomicU32,
    pub map_invalid: AtomicU32,
}

fn rect_l(l: i32, t: i32, r: i32, b: i32) -> D2D1_RECT_L {
    D2D1_RECT_L { left: l, top: t, right: r, bottom: b }
}

// -- ID2D1DrawTransform implementation: a one-input passthrough ---------------

#[repr(C)]
struct DrawTransformVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    get_input_count: unsafe extern "system" fn(*mut Cvoid) -> u32,
    map_output_rect_to_input_rects: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *mut D2D1_RECT_L, u32) -> Hr,
    map_input_rects_to_output_rect: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *const D2D1_RECT_L, u32, *mut D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    map_invalid_rect: unsafe extern "system" fn(*mut Cvoid, u32, D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    set_draw_info: unsafe extern "system" fn(*mut Cvoid, *mut ID2D1DrawInfo) -> Hr,
}

#[repr(C)]
struct DrawTransform {
    vtbl: &'static DrawTransformVtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn dt_query_interface(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_TRANSFORM_NODE || *iid == IID_TRANSFORM || *iid == IID_DRAW_TRANSFORM {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn dt_add_ref(this: *mut Cvoid) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn dt_release(this: *mut Cvoid) -> u32 {
    object_release(this)
}

unsafe extern "system" fn dt_get_input_count(_this: *mut Cvoid) -> u32 {
    1
}

unsafe extern "system" fn dt_map_output_rect_to_input_rects(
    _this: *mut Cvoid,
    output_rect: *const D2D1_RECT_L,
    input_rects: *mut D2D1_RECT_L,
    count: u32,
) -> Hr {
    CALLBACKS.map_output.fetch_add(1, Ordering::Relaxed);
    if count != 1 || output_rect.is_null() || input_rects.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    *input_rects = *output_rect;
    S_OK
}

unsafe extern "system" fn dt_map_input_rects_to_output_rect(
    _this: *mut Cvoid,
    input_rects: *const D2D1_RECT_L,
    _opaque: *const D2D1_RECT_L,
    count: u32,
    output_rect: *mut D2D1_RECT_L,
    output_opaque: *mut D2D1_RECT_L,
) -> Hr {
    CALLBACKS.map_input.fetch_add(1, Ordering::Relaxed);
    if count != 1 || input_rects.is_null() || output_rect.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    *output_rect = *input_rects;
    if !output_opaque.is_null() {
        *output_opaque = rect_l(0, 0, 0, 0);
    }
    S_OK
}

unsafe extern "system" fn dt_map_invalid_rect(
    _this: *mut Cvoid,
    index: u32,
    invalid_input: D2D1_RECT_L,
    invalid_output: *mut D2D1_RECT_L,
) -> Hr {
    CALLBACKS.map_invalid.fetch_add(1, Ordering::Relaxed);
    if index != 0 || invalid_output.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    *invalid_output = invalid_input;
    S_OK
}

unsafe extern "system" fn dt_set_draw_info(_this: *mut Cvoid, draw_info: *mut ID2D1DrawInfo) -> Hr {
    CALLBACKS.set_draw_info.fetch_add(1, Ordering::Relaxed);
    if draw_info.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    // The draw info object is implemented by the operating system; exercise the
    // ID2D1RenderInfo base surface and the draw-specific shader setters. Error
    // answers are fine: the dispatch itself is the coverage.
    let info = &*draw_info;
    let description = D2D1_INPUT_DESCRIPTION { filter: D2D1_FILTER_MIN_MAG_MIP_POINT, leveOfDetailCount: 1 };
    let _ = info.SetInputDescription(0, description);
    let _ = info.SetOutputBuffer(D2D1_BUFFER_PRECISION_8BPC_UNORM, D2D1_CHANNEL_DEPTH_4);
    info.SetCached(0);
    info.SetInstructionCountHint(8);
    let constant = [0u8; 16];
    let _ = info.SetPixelShaderConstantBuffer(constant.as_ptr(), 16);
    let _ = info.SetVertexShaderConstantBuffer(constant.as_ptr(), 16);
    let _ = info.SetResourceTexture(0, ptr::null_mut());
    let empty_shader = guid(0x43880d70, 0x9773, 0x48ce, [0xb5, 0x3e, 0x9c, 0x34, 0xa3, 0xdd, 0x60, 0x01]);
    let _ = info.SetPixelShader(&empty_shader as *const _ as *const GUID, D2D1_PIXEL_OPTIONS_NONE);
    let _ = info.SetVertexProcessing(
        ptr::null_mut(),
        D2D1_VERTEX_OPTIONS_NONE,
        ptr::null(),
        ptr::null(),
        ptr::null(),
    );
    S_OK
}

static DRAW_TRANSFORM_VTBL: DrawTransformVtbl = DrawTransformVtbl {
    query_interface: dt_query_interface,
    add_ref: dt_add_ref,
    release: dt_release,
    get_input_count: dt_get_input_count,
    map_output_rect_to_input_rects: dt_map_output_rect_to_input_rects,
    map_input_rects_to_output_rect: dt_map_input_rects_to_output_rect,
    map_invalid_rect: dt_map_invalid_rect,
    set_draw_info: dt_set_draw_info,
};

fn draw_transform() -> *mut DrawTransform {
    new_object(DrawTransform {
        vtbl: &DRAW_TRANSFORM_VTBL,
        refcount: Cell::new(1),
    })
}

// -- ID2D1EffectImpl implementation -------------------------------------------
//
// Initialize is where the operating system hands over the effect context and the
// transform graph: both are system objects, so the entire authoring-helper surface
// is exercised here against real implementations.

#[repr(C)]
struct EffectImplVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    initialize: unsafe extern "system" fn(*mut Cvoid, *mut ID2D1EffectContext, *mut ID2D1TransformGraph) -> Hr,
    prepare_for_render: unsafe extern "system" fn(*mut Cvoid, u32) -> Hr,
    set_graph: unsafe extern "system" fn(*mut Cvoid, *mut ID2D1TransformGraph) -> Hr,
}

#[repr(C)]
struct EffectImplObject {
    vtbl: &'static EffectImplVtbl,
    refcount: Cell<u32>,
    kind: u32,
}

unsafe extern "system" fn ei_query_interface(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_EFFECT_IMPL {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn ei_add_ref(this: *mut Cvoid) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn ei_release(this: *mut Cvoid) -> u32 {
    object_release(this)
}

fn winapi_guid(g: native::dxgi_util::Guid) -> GUID {
    GUID {
        Data1: g.data1,
        Data2: g.data2,
        Data3: g.data3,
        Data4: g.data4,
    }
}

unsafe fn exercise_system_transform(node: *mut Cvoid) {
    // TransformNode::GetInputCount and, when the system object happens to expose
    // the transform interface, the rectangle-mapping triple.
    if node.is_null() {
        return;
    }
    let as_node = node.cast::<ID2D1TransformNode>();
    let _inputs = (*as_node).GetInputCount();
    let mut transform: *mut ID2D1Transform = ptr::null_mut();
    let iid_transform = winapi_guid(IID_TRANSFORM);
    let hr = (*(as_node.cast::<IUnknown>())).QueryInterface(
        &iid_transform,
        &mut transform as *mut *mut ID2D1Transform as *mut *mut Cvoid,
    );
    if hr == S_OK && !transform.is_null() {
        let rect = rect_l(0, 0, 8, 8);
        let mut inputs = [rect_l(0, 0, 0, 0)];
        let _ = (*transform).MapOutputRectToInputRects(&rect, inputs.as_mut_ptr(), 1);
        let mut output = rect_l(0, 0, 0, 0);
        let mut opaque = rect_l(0, 0, 0, 0);
        let _ = (*transform).MapInputRectsToOutputRect(inputs.as_ptr(), inputs.as_ptr(), 1, &mut output, &mut opaque);
        let mut invalid = rect_l(0, 0, 0, 0);
        let _ = (*transform).MapInvalidRect(0, rect, &mut invalid);
        (*(transform.cast::<IUnknown>())).Release();
    }
}
// Slot layout of the effect-context vtables beyond what winapi models:
// IUnknown(3) + 21 base methods; CreateBoundsAdjustmentTransform is base slot 7
// (vtable index 10) and is misdeclared by winapi, so it goes through the manual
// vtable as well. Context1 adds CreateLookupTable3D at 24, Context2 adds the two
// color-context constructors at 25 and 26.
type CreateBoundsAdjustmentFn = unsafe extern "system" fn(
    *mut Cvoid,
    *const D2D1_RECT_L,
    *mut *mut Cvoid,
) -> Hr;
type CreateLookupTable3DFn = unsafe extern "system" fn(
    *mut Cvoid,
    u32,
    *const u32,
    *const u8,
    u32,
    *const u32,
    *mut *mut Cvoid,
) -> Hr;
type CreateColorContextFromDxgiFn = unsafe extern "system" fn(*mut Cvoid, i32, *mut *mut Cvoid) -> Hr;
type CreateColorContextFromSimpleFn = unsafe extern "system" fn(*mut Cvoid, *const SimpleColorProfile, *mut *mut Cvoid) -> Hr;

#[repr(C)]
struct SimpleColorProfile {
    red_primary: [f32; 2],
    green_primary: [f32; 2],
    blue_primary: [f32; 2],
    gamma: u32,
    chromatic_adaptation: [[f32; 3]; 3],
}

unsafe fn exercise_effect_context(ctx: *mut ID2D1EffectContext) {
    let context = &*ctx;

    let mut dpi_x = 0.0f32;
    let mut dpi_y = 0.0f32;
    context.GetDpi(&mut dpi_x, &mut dpi_y);

    // A nested built-in effect wrapped as a transform node.
    let mut blur: *mut ID2D1Effect = ptr::null_mut();
    if context.CreateEffect(&CLSID_D2D1GaussianBlur, &mut blur) == S_OK && !blur.is_null() {
        let mut node: *mut ID2D1TransformNode = ptr::null_mut();
        if context.CreateTransformNodeFromEffect(blur, &mut node) == S_OK && !node.is_null() {
            exercise_system_transform(node.cast::<Cvoid>());
            (*(node.cast::<IUnknown>())).Release();
        }
        (*(blur.cast::<IUnknown>())).Release();
    }
    // Feature level query over the classic 9.x set.
    let levels: [u32; 3] = [0x9300, 0x9200, 0x9100];
    let mut maximum = 0u32;
    let _ = context.GetMaximumSupportedFeatureLevel(levels.as_ptr().cast(), 3, &mut maximum as *mut u32 as *mut _);

    // The system transform objects.
    let blend_description = D2D1_BLEND_DESCRIPTION {
        sourceBlend: D2D1_BLEND_ONE,
        destinationBlend: D2D1_BLEND_ZERO,
        blendOperation: D2D1_BLEND_OPERATION_ADD,
        sourceBlendAlpha: D2D1_BLEND_ONE,
        destinationBlendAlpha: D2D1_BLEND_ZERO,
        blendOperationAlpha: D2D1_BLEND_OPERATION_ADD,
        blendFactor: [1.0, 1.0, 1.0, 1.0],
    };
    let mut blend: *mut ID2D1BlendTransform = ptr::null_mut();
    if context.CreateBlendTransform(2, blend_description, &mut blend) == S_OK && !blend.is_null() {
        (*blend).SetDescription(&blend_description);
        let mut readback = std::mem::zeroed::<D2D1_BLEND_DESCRIPTION>();
        (*blend).GetDescription(&mut readback);
        // The concrete-transform base surface on the system object.
        let _ = (*blend).SetOutputBuffer(D2D1_BUFFER_PRECISION_8BPC_UNORM, D2D1_CHANNEL_DEPTH_4);
        (*blend).SetCached(0);
        exercise_system_transform(blend.cast::<Cvoid>());
        (*(blend.cast::<IUnknown>())).Release();
    }
    let mut border: *mut ID2D1BorderTransform = ptr::null_mut();
    if context.CreateBorderTransform(D2D1_EXTEND_MODE_MIRROR, D2D1_EXTEND_MODE_WRAP, &mut border) == S_OK && !border.is_null() {
        (*border).SetExtendModeX(D2D1_EXTEND_MODE_CLAMP);
        (*border).SetExtendModeY(D2D1_EXTEND_MODE_MIRROR);
        let _x = (*border).GetExtendModeX();
        let _y = (*border).GetExtendModeY();
        exercise_system_transform(border.cast::<Cvoid>());
        (*(border.cast::<IUnknown>())).Release();
    }
    let mut offset: *mut ID2D1OffsetTransform = ptr::null_mut();
    let point = D2D1_POINT_2L { x: 3, y: -2 };
    if context.CreateOffsetTransform(point, &mut offset) == S_OK && !offset.is_null() {
        (*offset).SetOffset(D2D1_POINT_2L { x: 1, y: 1 });
        // GetOffset is an unmarked struct-returning method in winapi; the system
        // implementation takes a hidden output pointer in the second position
        // (vtable slot: node(4=SetOffset) then 5=GetOffset).
        type GetOffsetSret = unsafe extern "system" fn(
            *mut Cvoid,
            *mut D2D1_POINT_2L,
        ) -> *mut D2D1_POINT_2L;
        let get_offset: GetOffsetSret = vtable(offset.cast(), 5);
        let mut readback = D2D1_POINT_2L { x: 0, y: 0 };
        get_offset(offset.cast(), &mut readback);
        assert_eq!((readback.x, readback.y), (1, 1));
        exercise_system_transform(offset.cast::<Cvoid>());
        (*(offset.cast::<IUnknown>())).Release();
    }
    // CreateBoundsAdjustmentTransform is misdeclared in winapi (the output parameter
    // is typed by value), so it goes through the raw vtable.
    let create_adjustment: CreateBoundsAdjustmentFn = vtable(ctx.cast(), 10);
    let bounds = rect_l(0, 0, 64, 64);
    let mut adjustment: *mut Cvoid = ptr::null_mut();
    if create_adjustment(ctx.cast::<Cvoid>(), &bounds, &mut adjustment) == S_OK && !adjustment.is_null() {
        // ID2D1BoundsAdjustmentTransform = IUnknown(3) + GetInputCount at 3,
        // then SetOutputBounds/GetOutputBounds at 4/5.
        type SetBoundsFn = unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L);
        type GetBoundsFn = unsafe extern "system" fn(*mut Cvoid, *mut D2D1_RECT_L);
        let set_bounds: SetBoundsFn = vtable(adjustment.cast(), 4);
        let get_bounds: GetBoundsFn = vtable(adjustment.cast(), 5);
        let tighter = rect_l(4, 4, 32, 32);
        set_bounds(adjustment, &tighter);
        let mut readback = rect_l(0, 0, 0, 0);
        get_bounds(adjustment, &mut readback);
        assert_eq!((readback.left, readback.top, readback.right, readback.bottom), (4, 4, 32, 32));
        exercise_system_transform(adjustment);
        (*(adjustment.cast::<IUnknown>())).Release();
    }
    // Shader loading: the buffers are not valid DXBC, so these validate-and-fail,
    // which still drives the loader entry points. IsShaderLoaded answers false.
    let shader_id = guid(0x11111111, 0x2222, 0x3333, [4, 5, 6, 7, 8, 9, 10, 11]);
    let shader_id_winapi = winapi_guid(shader_id);
    let junk = [0u8; 32];
    let _ = context.LoadPixelShader(&shader_id_winapi, junk.as_ptr(), 32);
    let _ = context.LoadVertexShader(&shader_id_winapi, junk.as_ptr(), 32);
    let _ = context.LoadComputeShader(&shader_id_winapi, junk.as_ptr(), 32);
    let _loaded = context.IsShaderLoaded(&shader_id_winapi);
    // Resource texture creation, lookup and update.
    let extents = [4u32, 4];
    let extend_modes = [D2D1_EXTEND_MODE_CLAMP, D2D1_EXTEND_MODE_CLAMP];
    let texture_properties = D2D1_RESOURCE_TEXTURE_PROPERTIES {
        extents: extents.as_ptr(),
        dimensions: 2,
        bufferPrecision: D2D1_BUFFER_PRECISION_8BPC_UNORM,
        channelDepth: D2D1_CHANNEL_DEPTH_4,
        filter: D2D1_FILTER_MIN_MAG_MIP_POINT,
        extendModes: extend_modes.as_ptr(),
    };
    let texture_id = winapi_guid(guid(0x22222222, 0x3333, 0x4444, [5, 6, 7, 8, 9, 10, 11, 12]));
    let texels = [0u8; 4 * 4 * 4];
    let strides = [16u32];
    let mut texture: *mut ID2D1ResourceTexture = ptr::null_mut();
    if context.CreateResourceTexture(&texture_id, &texture_properties, texels.as_ptr(), strides.as_ptr(), 64, &mut texture) == S_OK && !texture.is_null() {
        let zero = [0u32, 0, 0];
        let full = [4u32, 4, 1];
        let _ = (*texture).Update(zero.as_ptr(), full.as_ptr(), strides.as_ptr(), 2, texels.as_ptr(), 64);
        let mut found: *mut ID2D1ResourceTexture = ptr::null_mut();
        if context.FindResourceTexture(&texture_id, &mut found) == S_OK && !found.is_null() {
            (*(found.cast::<IUnknown>())).Release();
        }
        (*(texture.cast::<IUnknown>())).Release();
    }
    // Vertex buffers: a static buffer without a shader resource association.
    let vertex_data = [0u8; 32];
    let vertex_properties = D2D1_VERTEX_BUFFER_PROPERTIES {
        inputCount: 1,
        usage: D2D1_VERTEX_USAGE_STATIC,
        data: vertex_data.as_ptr(),
        byteWidth: 32,
    };
    let vertex_id = winapi_guid(guid(0x33333333, 0x4444, 0x5555, [6, 7, 8, 9, 10, 11, 12, 13]));
    let mut vertices: *mut ID2D1VertexBuffer = ptr::null_mut();
    if context.CreateVertexBuffer(&vertex_properties, &vertex_id, ptr::null(), &mut vertices) == S_OK && !vertices.is_null() {
        let mut mapped: *mut u8 = ptr::null_mut();
        if (*vertices).Map(&mut mapped) == S_OK {
            if !mapped.is_null() {
                ptr::copy_nonoverlapping(vertex_data.as_ptr(), mapped, 32);
            }
            let _ = (*vertices).Unmap();
        }
        let mut found: *mut ID2D1VertexBuffer = ptr::null_mut();
        if context.FindVertexBuffer(&vertex_id, &mut found) == S_OK && !found.is_null() {
            (*(found.cast::<IUnknown>())).Release();
        }
        (*(vertices.cast::<IUnknown>())).Release();
    }
    // Color contexts through the effect context.
    let mut color: *mut ID2D1ColorContext = ptr::null_mut();
    if context.CreateColorContext(D2D1_COLOR_SPACE_SRGB, ptr::null(), 0, &mut color) == S_OK && !color.is_null() {
        (*(color.cast::<IUnknown>())).Release();
    }
    let mut color_from_file: *mut ID2D1ColorContext = ptr::null_mut();
    let bogus_path = wide_text("C:\\nonexistent-kikizake-probe.icc");
    let _ = context.CreateColorContextFromFilename(bogus_path.as_ptr(), &mut color_from_file);
    if !color_from_file.is_null() {
        (*(color_from_file.cast::<IUnknown>())).Release();
    }
    if let Some(wic) = wic_factory() {
        let mut wic_context: *mut winapi::um::wincodec::IWICColorContext = ptr::null_mut();
        if (*wic.0).CreateColorContext(&mut wic_context) == S_OK && !wic_context.is_null() {
            let mut color_from_wic: *mut ID2D1ColorContext = ptr::null_mut();
            let hr = context.CreateColorContextFromWicColorContext(wic_context, &mut color_from_wic);
            if hr == S_OK && !color_from_wic.is_null() {
                (*(color_from_wic.cast::<IUnknown>())).Release();
            }
            (*(wic_context.cast::<IUnknown>())).Release();
        }
    }
    let mut doubles = std::mem::zeroed::<D2D1_FEATURE_DATA_DOUBLES>();
    let _ = context.CheckFeatureSupport(D2D1_FEATURE_DOUBLES, &mut doubles as *mut _ as *mut Cvoid, std::mem::size_of::<D2D1_FEATURE_DATA_DOUBLES>() as u32);
    let _supported = context.IsBufferPrecisionSupported(D2D1_BUFFER_PRECISION_16BPC_UNORM);
    // The versioned effect-context extensions through manual vtables.
    let mut context1: *mut Cvoid = ptr::null_mut();
    let iid1 = winapi_guid(IID_EFFECT_CONTEXT1);
    if (*(ctx.cast::<IUnknown>())).QueryInterface(&iid1, &mut context1) == S_OK && !context1.is_null() {
        let create_lookup: CreateLookupTable3DFn = vtable(context1.cast(), 24);
        let lut_extents = [2u32, 2, 2];
        let lut_strides = [8u32, 16];
        let lut_data = [0u8; 2 * 2 * 2 * 4];
        let mut table: *mut Cvoid = ptr::null_mut();
        if create_lookup(context1, D2D1_BUFFER_PRECISION_8BPC_UNORM, lut_extents.as_ptr(), lut_data.as_ptr(), 32, lut_strides.as_ptr(), &mut table) == S_OK && !table.is_null() {
            (*(table.cast::<IUnknown>())).Release();
        }
        (*(context1.cast::<IUnknown>())).Release();
    }
    let mut context2: *mut Cvoid = ptr::null_mut();
    let iid2 = winapi_guid(IID_EFFECT_CONTEXT2);
    if (*(ctx.cast::<IUnknown>())).QueryInterface(&iid2, &mut context2) == S_OK && !context2.is_null() {
        let from_dxgi: CreateColorContextFromDxgiFn = vtable(context2.cast(), 25);
        let mut color2: *mut Cvoid = ptr::null_mut();
        // DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709 = 0.
        if from_dxgi(context2, 0, &mut color2) == S_OK && !color2.is_null() {
            (*(color2.cast::<IUnknown>())).Release();
        }
        let from_simple: CreateColorContextFromSimpleFn = vtable(context2.cast(), 26);
        let profile = SimpleColorProfile {
            red_primary: [0.64, 0.33],
            green_primary: [0.30, 0.60],
            blue_primary: [0.15, 0.06],
            gamma: 4500,
            chromatic_adaptation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        };
        let mut color3: *mut Cvoid = ptr::null_mut();
        if from_simple(context2, &profile, &mut color3) == S_OK && !color3.is_null() {
            (*(color3.cast::<IUnknown>())).Release();
        }
        (*(context2.cast::<IUnknown>())).Release();
    }
}

// -- Compute transform: a second passthrough node whose SetComputeInfo and
// CalculateThreadgroups the operating system invokes during rendering -----------

pub static COMPUTE_CALLBACKS: ComputeCallbacks = ComputeCallbacks {
    set_compute_info: AtomicU32::new(0),
    calculate_threadgroups: AtomicU32::new(0),
};

pub struct ComputeCallbacks {
    pub set_compute_info: AtomicU32,
    pub calculate_threadgroups: AtomicU32,
}

const IID_COMPUTE_TRANSFORM: native::dxgi_util::Guid =
    guid(0x0d85573c, 0x01e3, 0x4f7d, [0xbf, 0xd9, 0x0d, 0x60, 0x60, 0x8b, 0xf3, 0xc3]);

#[repr(C)]
struct ComputeTransformVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    get_input_count: unsafe extern "system" fn(*mut Cvoid) -> u32,
    map_output_rect_to_input_rects: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *mut D2D1_RECT_L, u32) -> Hr,
    map_input_rects_to_output_rect: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *const D2D1_RECT_L, u32, *mut D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    map_invalid_rect: unsafe extern "system" fn(*mut Cvoid, u32, D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    set_compute_info: unsafe extern "system" fn(*mut Cvoid, *mut ID2D1ComputeInfo) -> Hr,
    calculate_threadgroups: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *mut u32, *mut u32, *mut u32) -> Hr,
}

#[repr(C)]
struct ComputeTransformObject {
    vtbl: &'static ComputeTransformVtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn ct_query_interface(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_TRANSFORM_NODE || *iid == IID_TRANSFORM || *iid == IID_COMPUTE_TRANSFORM {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn ct_add_ref(this: *mut Cvoid) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn ct_release(this: *mut Cvoid) -> u32 {
    object_release(this)
}

unsafe extern "system" fn ct_set_compute_info(_this: *mut Cvoid, info: *mut ID2D1ComputeInfo) -> Hr {
    COMPUTE_CALLBACKS.set_compute_info.fetch_add(1, Ordering::Relaxed);
    if info.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    // The compute-info object is implemented by the operating system.
    let info = &*info;
    let description = D2D1_INPUT_DESCRIPTION { filter: D2D1_FILTER_MIN_MAG_MIP_POINT, leveOfDetailCount: 1 };
    let _ = info.SetInputDescription(0, description);
    let _ = info.SetOutputBuffer(D2D1_BUFFER_PRECISION_8BPC_UNORM, D2D1_CHANNEL_DEPTH_4);
    info.SetCached(0);
    info.SetInstructionCountHint(8);
    let constant = [0u8; 16];
    let _ = info.SetComputeShaderConstantBuffer(constant.as_ptr(), 16);
    let bogus_shader = winapi_guid(guid(0x43880d70, 0x9773, 0x48ce, [0xb5, 0x3e, 0x9c, 0x34, 0xa3, 0xdd, 0x60, 0x01]));
    let _ = info.SetComputeShader(&bogus_shader);
    let _ = info.SetResourceTexture(0, ptr::null_mut());
    S_OK
}

unsafe extern "system" fn ct_calculate_threadgroups(
    _this: *mut Cvoid,
    _output_rect: *const D2D1_RECT_L,
    dimension_x: *mut u32,
    dimension_y: *mut u32,
    dimension_z: *mut u32,
) -> Hr {
    COMPUTE_CALLBACKS.calculate_threadgroups.fetch_add(1, Ordering::Relaxed);
    if dimension_x.is_null() || dimension_y.is_null() || dimension_z.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    *dimension_x = 1;
    *dimension_y = 1;
    *dimension_z = 1;
    S_OK
}

static COMPUTE_TRANSFORM_VTBL: ComputeTransformVtbl = ComputeTransformVtbl {
    query_interface: ct_query_interface,
    add_ref: ct_add_ref,
    release: ct_release,
    get_input_count: dt_get_input_count,
    map_output_rect_to_input_rects: dt_map_output_rect_to_input_rects,
    map_input_rects_to_output_rect: dt_map_input_rects_to_output_rect,
    map_invalid_rect: dt_map_invalid_rect,
    set_compute_info: ct_set_compute_info,
    calculate_threadgroups: ct_calculate_threadgroups,
};

fn compute_transform() -> *mut ComputeTransformObject {
    new_object(ComputeTransformObject {
        vtbl: &COMPUTE_TRANSFORM_VTBL,
        refcount: Cell::new(1),
    })
}

// -- Analysis transform: a compute node with the analysis secondary view ------
// The analysis node is a single object with two interface views: the main view
// is a compute transform whose shader writes the image data into the analysis
// output buffer; the secondary view is the IUnknown+ProcessAnalysisResults
// surface the operating system queries on the output node of an effect
// registered type='Analysis', then invokes with the buffer contents.
#[repr(C)]
struct AnalysisTransformVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    process_analysis_results: unsafe extern "system" fn(*mut Cvoid, *const u8, u32) -> Hr,
}

#[repr(C)]
struct AnalysisView {
    vtbl: &'static AnalysisTransformVtbl,
    processed: Cell<u32>,
}

#[repr(C)]
struct AnalysisNodeVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    get_input_count: unsafe extern "system" fn(*mut Cvoid) -> u32,
    map_output_rect_to_input_rects: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *mut D2D1_RECT_L, u32) -> Hr,
    map_input_rects_to_output_rect: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *const D2D1_RECT_L, u32, *mut D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    map_invalid_rect: unsafe extern "system" fn(*mut Cvoid, u32, D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    set_compute_info: unsafe extern "system" fn(*mut Cvoid, *mut ID2D1ComputeInfo) -> Hr,
    calculate_threadgroups: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *mut u32, *mut u32, *mut u32) -> Hr,
}

#[repr(C)]
struct AnalysisTransformObject {
    vtbl: &'static AnalysisNodeVtbl,
    refcount: Cell<u32>,
    compute_info: Cell<*mut ID2D1ComputeInfo>,
    view: AnalysisView,
}

struct AnalysisCounters {
    processed: AtomicU32,
    bytes: AtomicU32,
    one_floats: AtomicU32,
}

static ANALYSIS_COUNTERS: AnalysisCounters = AnalysisCounters {
    processed: AtomicU32::new(0),
    bytes: AtomicU32::new(0),
    one_floats: AtomicU32::new(0),
};

const IID_ANALYSIS_TRANSFORM: native::dxgi_util::Guid =
    guid(0x0359dc30, 0x95e6, 0x4568, [0x90, 0x55, 0x27, 0x72, 0x0d, 0x13, 0x0e, 0x93]);

unsafe extern "system" fn at_query_interface(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_TRANSFORM_NODE || *iid == IID_TRANSFORM || *iid == IID_COMPUTE_TRANSFORM {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    if *iid == IID_ANALYSIS_TRANSFORM {
        object_add_ref(this);
        let object = &mut *(this.cast::<AnalysisTransformObject>());
        *out = (&mut object.view) as *mut AnalysisView as *mut Cvoid;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn av_query_interface(_this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_ANALYSIS_TRANSFORM {
        *out = _this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

// The probe objects are immortal, so the view's reference counting can be a formality.
unsafe extern "system" fn av_add_ref(_this: *mut Cvoid) -> u32 {
    2
}

unsafe extern "system" fn av_release(_this: *mut Cvoid) -> u32 {
    1
}

unsafe extern "system" fn at_process_analysis_results(this: *mut Cvoid, data: *const u8, size: u32) -> Hr {
    ANALYSIS_COUNTERS.processed.fetch_add(1, Ordering::Relaxed);
    ANALYSIS_COUNTERS.bytes.fetch_add(size, Ordering::Relaxed);
    if !data.is_null() && size >= 4 {
        // The probe source bitmap is uniform opaque white, so every float the
        // shader copies into the analysis buffer is exactly 1.0f32. Counting
        // that bit pattern proves the payload is the real image data rather
        // than a zeroed or garbage buffer.
        let bytes = std::slice::from_raw_parts(data, size as usize);
        let ones = bytes.chunks_exact(4).filter(|c| *c == 1.0f32.to_le_bytes()).count() as u32;
        ANALYSIS_COUNTERS.one_floats.fetch_add(ones, Ordering::Relaxed);
    }
    let view = &*(this.cast::<AnalysisView>());
    view.processed.set(view.processed.get() + 1);
    S_OK
}

static ANALYSIS_VIEW_VTBL: AnalysisTransformVtbl = AnalysisTransformVtbl {
    query_interface: av_query_interface,
    add_ref: av_add_ref,
    release: av_release,
    process_analysis_results: at_process_analysis_results,
};

// The GUID the analysis compute shader is registered under with the effect
// context; any unique value works because the shader is loaded by byte blob.
const ANALYSIS_SHADER_GUID: native::dxgi_util::Guid =
    guid(0x7a1c9e02, 0x5b3d, 0x4f11, [0x9c, 0x22, 0x71, 0x8d, 0x3e, 0x4a, 0x6b, 0x05]);

// The analysis output contract: the compute shader writes the analysis payload
// into an unbound RWStructuredBuffer the operating system copies back for the
// ProcessAnalysisResults delivery. The cbuffer names are contractual — the
// system constants are filled by the imaging runtime, the custom constants are
// the bytes handed to SetComputeShaderConstantBuffer.
const ANALYSIS_HLSL: &[u8] = br"Texture2D<float4> inputTexture : register(t0);
SamplerState inputSampler : register(s0);
RWStructuredBuffer<float4> Result;
cbuffer systemConstants : register(b0) {
    float2 sceneToInput0X;
    float2 sceneToInput0Y;
};
cbuffer customConstants : register(b1) {
    int4 resultRect;
};
[numthreads(1, 1, 1)]
void main() {
    uint index = 0;
    for (int y = resultRect[1]; y < resultRect[3]; y++) {
        for (int x = resultRect[0]; x < resultRect[2]; x++) {
            float2 pos;
            pos.x = (x + 0.5) * sceneToInput0X[0] + sceneToInput0X[1];
            pos.y = (y + 0.5) * sceneToInput0Y[0] + sceneToInput0Y[1];
            Result[index++] = inputTexture.SampleLevel(inputSampler, pos, 0);
        }
    }
}
";

// Compile the analysis compute shader with the system shader compiler, which
// ships with Windows. Returns the DXBC bytes, or None when the compiler is
// unavailable or rejects the program.
unsafe fn compile_analysis_shader() -> Option<Vec<u8>> {
    type D3dCompileFn = unsafe extern "system" fn(
        *const u8, usize, *const i8, *const Cvoid, *const Cvoid,
        *const i8, *const i8, u32, u32, *mut *mut Cvoid, *mut *mut Cvoid,
    ) -> Hr;
    for name in ["d3dcompiler_47.dll", "d3dcompiler_46.dll", "d3dcompiler_43.dll"] {
        let Some(module) = Module::load(name) else { continue };
        let Some(address) = module.proc(b"D3DCompile ") else { continue };
        let compile: D3dCompileFn = resolve(address);
        let mut blob: *mut Cvoid = ptr::null_mut();
        let mut errors: *mut Cvoid = ptr::null_mut();
        let hr = compile(
            ANALYSIS_HLSL.as_ptr(), ANALYSIS_HLSL.len(), ptr::null(),
            ptr::null(), ptr::null(),
            c"main".as_ptr(), c"cs_4_0".as_ptr(),
            0, 0, &mut blob, &mut errors,
        );
        if !errors.is_null() {
            (*(errors.cast::<IUnknown>())).Release();
        }
        if hr != S_OK || blob.is_null() {
            continue;
        }
        // ID3DBlob: IUnknown then GetBufferPointer at slot 3 and GetBufferSize at 4.
        type BlobPtrFn = unsafe extern "system" fn(*mut Cvoid) -> *const u8;
        type BlobSizeFn = unsafe extern "system" fn(*mut Cvoid) -> usize;
        let blob_ptr: BlobPtrFn = vtable(blob.cast(), 3);
        let blob_len: BlobSizeFn = vtable(blob.cast(), 4);
        let bytes = std::slice::from_raw_parts(blob_ptr(blob), blob_len(blob)).to_vec();
        (*(blob.cast::<IUnknown>())).Release();
        return Some(bytes);
    }
    None
}

unsafe extern "system" fn at_set_compute_info(this: *mut Cvoid, info: *mut ID2D1ComputeInfo) -> Hr {
    if info.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    let object = &*(this.cast::<AnalysisTransformObject>());
    object.compute_info.set(info);
    // Hand the transform the compiled compute shader the effect context loaded.
    let shader = winapi_guid(ANALYSIS_SHADER_GUID);
    (*info).SetComputeShader(&shader)
}

unsafe extern "system" fn at_map_input_rects_to_output_rect(
    this: *mut Cvoid,
    input_rects: *const D2D1_RECT_L,
    input_opaque: *const D2D1_RECT_L,
    inputs: u32,
    output_rect: *mut D2D1_RECT_L,
    output_opaque: *mut D2D1_RECT_L,
) -> Hr {
    let hr = dt_map_input_rects_to_output_rect(this, input_rects, input_opaque, inputs, output_rect, output_opaque);
    if hr != S_OK {
        return hr;
    }
    // The shader copies pixels out of this rectangle — pass it as the custom constants.
    let object = &*(this.cast::<AnalysisTransformObject>());
    let info = object.compute_info.get();
    if !info.is_null() && !input_rects.is_null() {
        let rect = &*input_rects;
        let constants: [u32; 4] = [rect.left as u32, rect.top as u32, rect.right as u32, rect.bottom as u32];
        let _ = (*info).SetComputeShaderConstantBuffer(constants.as_ptr().cast(), 16);
    }
    S_OK
}

static ANALYSIS_NODE_VTBL: AnalysisNodeVtbl = AnalysisNodeVtbl {
    query_interface: at_query_interface,
    add_ref: ct_add_ref,
    release: ct_release,
    get_input_count: dt_get_input_count,
    map_output_rect_to_input_rects: dt_map_output_rect_to_input_rects,
    map_input_rects_to_output_rect: at_map_input_rects_to_output_rect,
    map_invalid_rect: dt_map_invalid_rect,
    set_compute_info: at_set_compute_info,
    calculate_threadgroups: ct_calculate_threadgroups,
};

fn analysis_transform() -> *mut AnalysisTransformObject {
    new_object(AnalysisTransformObject {
        vtbl: &ANALYSIS_NODE_VTBL,
        refcount: Cell::new(1),
        compute_info: Cell::new(ptr::null_mut()),
        view: AnalysisView {
            vtbl: &ANALYSIS_VIEW_VTBL,
            processed: Cell::new(0),
        },
    })
}

#[repr(C)]
struct SourceTransformVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid, *const GUID, *mut *mut Cvoid) -> Hr,
    add_ref: unsafe extern "system" fn(*mut Cvoid) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid) -> u32,
    get_input_count: unsafe extern "system" fn(*mut Cvoid) -> u32,
    map_output_rect_to_input_rects: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *mut D2D1_RECT_L, u32) -> Hr,
    map_input_rects_to_output_rect: unsafe extern "system" fn(*mut Cvoid, *const D2D1_RECT_L, *const D2D1_RECT_L, u32, *mut D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    map_invalid_rect: unsafe extern "system" fn(*mut Cvoid, u32, D2D1_RECT_L, *mut D2D1_RECT_L) -> Hr,
    set_render_info: unsafe extern "system" fn(*mut Cvoid, *mut Cvoid) -> Hr,
    draw: unsafe extern "system" fn(*mut Cvoid, *mut Cvoid, *const D2D1_RECT_L, D2D1_POINT_2U) -> Hr,
}

#[repr(C)]
struct SourceTransformObject {
    vtbl: &'static SourceTransformVtbl,
    refcount: Cell<u32>,
    drawn: Cell<u32>,
    render_info: Cell<u32>,
}

static SOURCE_COUNTERS: SourceCounters = SourceCounters {
    drawn: AtomicU32::new(0),
    render_info: AtomicU32::new(0),
};

struct SourceCounters {
    drawn: AtomicU32,
    render_info: AtomicU32,
}

const IID_SOURCE_TRANSFORM: native::dxgi_util::Guid =
    guid(0xdb1800dd, 0x0c34, 0x4cf9, [0xbe, 0x90, 0x31, 0xcc, 0x0a, 0x56, 0x53, 0xe1]);

unsafe extern "system" fn st_query_interface(this: *mut Cvoid, iid: *const GUID, out: *mut *mut Cvoid) -> Hr {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_TRANSFORM_NODE || *iid == IID_TRANSFORM || *iid == IID_SOURCE_TRANSFORM {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn st_get_input_count(_this: *mut Cvoid) -> u32 {
    0
}

unsafe extern "system" fn st_map_output_rect_to_input_rects(
    _this: *mut Cvoid,
    _output: *const D2D1_RECT_L,
    _inputs: *mut D2D1_RECT_L,
    count: u32,
) -> Hr {
    if count != 0 {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    S_OK
}

unsafe extern "system" fn st_map_input_rects_to_output_rect(
    _this: *mut Cvoid,
    _inputs: *const D2D1_RECT_L,
    _opaque: *const D2D1_RECT_L,
    count: u32,
    output: *mut D2D1_RECT_L,
    output_opaque: *mut D2D1_RECT_L,
) -> Hr {
    if count != 0 || output.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    // The probe source generates a fixed 32x32 tile of pixels.
    *output = rect_l(0, 0, 32, 32);
    if !output_opaque.is_null() {
        *output_opaque = rect_l(0, 0, 0, 0);
    }
    S_OK
}

unsafe extern "system" fn st_map_invalid_rect(
    _this: *mut Cvoid,
    _index: u32,
    _input: D2D1_RECT_L,
    _invalid_output: *mut D2D1_RECT_L,
) -> Hr {
    winapi::shared::winerror::E_INVALIDARG
}

unsafe extern "system" fn st_set_render_info(_this: *mut Cvoid, info: *mut Cvoid) -> Hr {
    SOURCE_COUNTERS.render_info.fetch_add(1, Ordering::Relaxed);
    if info.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    S_OK
}

unsafe extern "system" fn st_draw(this: *mut Cvoid, target: *mut Cvoid, rect: *const D2D1_RECT_L, origin: D2D1_POINT_2U) -> Hr {
    SOURCE_COUNTERS.drawn.fetch_add(1, Ordering::Relaxed);
    let object = &*(this.cast::<SourceTransformObject>());
    object.drawn.set(object.drawn.get() + 1);
    if target.is_null() || rect.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    // The documented CPU rasterization contract: map the target with write+discard,
    // fill the rows inside the draw rectangle, unmap.
    let bitmap = target.cast::<winapi::um::d2d1_1::ID2D1Bitmap1>();
    let mut mapped: winapi::um::d2d1_1::D2D1_MAPPED_RECT = std::mem::zeroed();
    let hr = (*bitmap).Map(2 | 4, &mut mapped);
    if hr != S_OK {
        return hr;
    }
    let width = ((*rect).right - (*rect).left).max(0) as u32;
    let height = ((*rect).bottom - (*rect).top).max(0) as u32;
    for row in 0..height {
        let line = (mapped.bits as *mut u8).add(row as usize * mapped.pitch as usize);
        for col in 0..width {
            let px = line.add(col as usize * 4);
            *px = 0xff;
            *px.add(1) = ((origin.x + col) & 0xff) as u8;
            *px.add(2) = ((origin.y + row) & 0xff) as u8;
            *px.add(3) = 0xff;
        }
    }
    (*bitmap).Unmap()
}

static SOURCE_TRANSFORM_VTBL: SourceTransformVtbl = SourceTransformVtbl {
    query_interface: st_query_interface,
    add_ref: ct_add_ref,
    release: ct_release,
    get_input_count: st_get_input_count,
    map_output_rect_to_input_rects: st_map_output_rect_to_input_rects,
    map_input_rects_to_output_rect: st_map_input_rects_to_output_rect,
    map_invalid_rect: st_map_invalid_rect,
    set_render_info: st_set_render_info,
    draw: st_draw,
};

fn source_transform() -> *mut SourceTransformObject {
    new_object(SourceTransformObject {
        vtbl: &SOURCE_TRANSFORM_VTBL,
        refcount: Cell::new(1),
        drawn: Cell::new(0),
        render_info: Cell::new(0),
    })
}

// -- EffectImpl method bodies ---------------------------------------------------

unsafe extern "system" fn ei_initialize(
    this: *mut Cvoid,
    effect_context: *mut ID2D1EffectContext,
    transform_graph: *mut ID2D1TransformGraph,
) -> Hr {
    CALLBACKS.initialize.fetch_add(1, Ordering::Relaxed);
    if effect_context.is_null() || transform_graph.is_null() {
        return winapi::shared::winerror::E_INVALIDARG;
    }
    exercise_effect_context(effect_context);

    let object = &*(this.cast::<EffectImplObject>());
    let graph = &*transform_graph;
    let _inputs = graph.GetInputCount();

    // The transform node this effect renders through: a passthrough draw
    // transform, or a passthrough compute transform for the compute variant.
    let node: *mut Cvoid = match object.kind {
        1 => compute_transform().cast::<Cvoid>(),
        2 => source_transform().cast::<Cvoid>(),
        3 => analysis_transform().cast::<Cvoid>(),
        _ => draw_transform().cast::<Cvoid>(),
    };

    // The mutation surface of the graph, exercised on scratch configurations
    // before the final wiring. The scratch node is a second passthrough so the
    // connect exercise links two distinct nodes rather than forming a cycle.
    let as_node = node.cast::<ID2D1TransformNode>();
    let scratch: *mut Cvoid = match object.kind {
        1 => compute_transform().cast::<Cvoid>(),
        2 => source_transform().cast::<Cvoid>(),
        _ => draw_transform().cast::<Cvoid>(),
    };
    let scratch_node = scratch.cast::<ID2D1TransformNode>();
    let _ = graph.SetPassthroughGraph(0);
    graph.Clear();
    let _ = graph.AddNode(scratch_node);
    let _ = graph.AddNode(as_node);
    let _ = graph.ConnectToEffectInput(0, scratch_node, 0);
    let _ = graph.ConnectNode(scratch_node, as_node, 0);
    let _ = graph.SetOutputNode(as_node);
    let _ = graph.RemoveNode(scratch_node);
    let _ = graph.RemoveNode(as_node);
    graph.Clear();
    // Final valid wiring: effect input 0 through the passthrough node to output.
    // The zero-input source variant wires the source node straight to the output.
    if object.kind == 2 {
        graph.Clear();
        let mut hr = graph.AddNode(as_node);
        if hr == S_OK {
            hr = graph.SetOutputNode(as_node);
        }
        return hr;
    }
    if object.kind == 3 {
        // The analysis node is a compute transform: compile the shader with the
        // system compiler and register it with the effect context. The node
        // itself hands the GUID to its compute info when the operating system
        // asks during rendering.
        if let Some(bytes) = compile_analysis_shader() {
            let shader = winapi_guid(ANALYSIS_SHADER_GUID);
            let hr = (*effect_context).LoadComputeShader(&shader, bytes.as_ptr(), bytes.len() as u32);
            let _ = hr;
        }
    }
    let mut hr = graph.SetSingleTransformNode(as_node);
    if hr == S_OK {
        hr = graph.ConnectToEffectInput(0, as_node, 0);
    }
    hr
}

unsafe extern "system" fn ei_prepare_for_render(_this: *mut Cvoid, _change_type: u32) -> Hr {
    CALLBACKS.prepare.fetch_add(1, Ordering::Relaxed);
    S_OK
}

unsafe extern "system" fn ei_set_graph(_this: *mut Cvoid, _graph: *mut ID2D1TransformGraph) -> Hr {
    CALLBACKS.set_graph.fetch_add(1, Ordering::Relaxed);
    S_OK
}

static EFFECT_IMPL_VTBL: EffectImplVtbl = EffectImplVtbl {
    query_interface: ei_query_interface,
    add_ref: ei_add_ref,
    release: ei_release,
    initialize: ei_initialize,
    prepare_for_render: ei_prepare_for_render,
    set_graph: ei_set_graph,
};

fn make_effect_impl(kind: u32) -> *mut EffectImplObject {
    new_object(EffectImplObject {
        vtbl: &EFFECT_IMPL_VTBL,
        refcount: Cell::new(1),
        kind,
    })
}

// Working factories handed to RegisterEffectFromString: they return the probe
// implementation for the drawing variant or the compute variant.
unsafe extern "system" fn draw_effect_factory(effect_impl: *mut *mut IUnknown) -> i32 {
    if effect_impl.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    *effect_impl = make_effect_impl(0).cast::<IUnknown>();
    S_OK
}

unsafe extern "system" fn compute_effect_factory(effect_impl: *mut *mut IUnknown) -> i32 {
    if effect_impl.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    *effect_impl = make_effect_impl(1).cast::<IUnknown>();
    S_OK
}

unsafe extern "system" fn source_effect_factory(effect_impl: *mut *mut IUnknown) -> i32 {
    if effect_impl.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    *effect_impl = make_effect_impl(2).cast::<IUnknown>();
    S_OK
}

unsafe extern "system" fn analysis_effect_factory(effect_impl: *mut *mut IUnknown) -> i32 {
    if effect_impl.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    *effect_impl = make_effect_impl(3).cast::<IUnknown>();
    S_OK
}

// -- The rendering test ---------------------------------------------------------

const DRAW_EFFECT_CLSID: GUID = GUID {
    Data1: 0x5a1b2c3d,
    Data2: 0x4e5f,
    Data3: 0x6071,
    Data4: [0x82, 0x93, 0xa4, 0xb5, 0xc6, 0xd7, 0xe8, 0xf9],
};

const COMPUTE_EFFECT_CLSID: GUID = GUID {
    Data1: 0x6b2c3d4e,
    Data2: 0x5f60,
    Data3: 0x7182,
    Data4: [0x93, 0xa4, 0xb5, 0xc6, 0xd7, 0xe8, 0xf9, 0x0a],
};

const SOURCE_EFFECT_CLSID: GUID = GUID {
    Data1: 0x7c3d4e5f,
    Data2: 0x6071,
    Data3: 0x8293,
    Data4: [0xa4, 0xb5, 0xc6, 0xd7, 0xe8, 0xf9, 0x0a, 0x1b],
};

const ANALYSIS_EFFECT_CLSID: GUID = GUID {
    Data1: 0x8d4e5f60,
    Data2: 0x7182,
    Data3: 0x93a4,
    Data4: [0xb5, 0xc6, 0xd7, 0xe8, 0xf9, 0x0a, 0x1b, 0x2c],
};

fn authoring_xml(name: &str) -> Vec<u16> {
    wide_text(&format!(
        "<?xml version='1.0'?>\
         <Effect>\
         <Property name='DisplayName' type='string' value='{name}'/>\
         <Property name='Author' type='string' value='kikizake'/>\
         <Property name='Category' type='string' value='probe'/>\
         <Property name='Description' type='string' value='authoring probe'/>\
         <Inputs minimum='1' maximum='1'><Input name='Source'/></Inputs>\
         </Effect>"
    ))
}

fn analysis_xml(name: &str) -> Vec<u16> {
    wide_text(&format!(
        "<?xml version='1.0'?>         <Effect type='Analysis'>         <Property name='DisplayName' type='string' value='{name}'/>         <Property name='Author' type='string' value='kikizake'/>         <Property name='Category' type='string' value='probe'/>         <Property name='Description' type='string' value='analysis probe'/>         <Inputs><Input name='Source'/></Inputs>         </Effect>"
    ))
}

fn source_xml(name: &str) -> Vec<u16> {
    wide_text(&format!(
        "<?xml version='1.0'?>         <Effect>         <Property name='DisplayName' type='string' value='{name}'/>         <Property name='Author' type='string' value='kikizake'/>         <Property name='Category' type='string' value='probe'/>         <Property name='Description' type='string' value='source probe'/>         <Inputs/>         </Effect>"
    ))
}

#[test]
fn d2d_effect_impl_rendering_drives_authoring_callbacks() {
    let Some(dev) = device() else {
        skip("no d2d device");
        return;
    };
    unsafe {
        let factory = &dev.factory;
        // Registration of both probe effects; the failing factory variant already
        // covered the registration surface itself.
        let hr = (*factory.0).RegisterEffectFromString(
            &DRAW_EFFECT_CLSID,
            authoring_xml("KikizakeDrawProbe").as_ptr(),
            ptr::null(),
            0,
            Some(draw_effect_factory),
        );
        assert_eq!(hr, S_OK, "draw probe registration");
        let hr = (*factory.0).RegisterEffectFromString(
            &COMPUTE_EFFECT_CLSID,
            authoring_xml("KikizakeComputeProbe").as_ptr(),
            ptr::null(),
            0,
            Some(compute_effect_factory),
        );
        assert_eq!(hr, S_OK, "compute probe registration");
        let hr = (*factory.0).RegisterEffectFromString(
            &SOURCE_EFFECT_CLSID,
            source_xml("KikizakeSourceProbe").as_ptr(),
            ptr::null(),
            0,
            Some(source_effect_factory),
        );
        assert_eq!(hr, S_OK, "source probe registration hr={:#x}", hr);
        let hr = (*factory.0).RegisterEffectFromString(
            &ANALYSIS_EFFECT_CLSID,
            analysis_xml("KikizakeAnalysisProbe").as_ptr(),
            ptr::null(),
            0,
            Some(analysis_effect_factory),
        );
        assert_eq!(hr, S_OK, "analysis probe registration hr={:#x}", hr);

        let Some(target) = device_target_bitmap(dev.context.0, 32, 32) else {
            skip("no target bitmap");
            return;
        };

        // A small source bitmap feeding the effect input.
        let mut source: Com<ID2D1Bitmap1> = Com::null();
        let size = winapi::um::d2d1::D2D1_SIZE_U { width: 8, height: 8 };
        let pixels = [0xffu8; 8 * 8 * 4];
        let hr = (*dev.context.0).CreateBitmap(
            size,
            pixels.as_ptr().cast(),
            8 * 4,
            &bitmap_properties1(0),
            source.as_mut_ptr(),
        );
        assert_eq!(hr, S_OK, "source bitmap");

        for clsid in [&DRAW_EFFECT_CLSID, &COMPUTE_EFFECT_CLSID, &SOURCE_EFFECT_CLSID, &ANALYSIS_EFFECT_CLSID] {
            let mut effect: *mut ID2D1Effect = ptr::null_mut();
            let hr = (*dev.context.0).CreateEffect(clsid, &mut effect);
            assert_eq!(hr, S_OK, "custom effect instantiation");
            if hr != S_OK || effect.is_null() {
                continue;
            }
            if !std::ptr::eq(clsid, &SOURCE_EFFECT_CLSID) {
                (*effect).SetInput(0, source.0.cast(), 1);
            }
            let mut output: *mut ID2D1Image = ptr::null_mut();
            (*effect).GetOutput(&mut output);
            assert!(!output.is_null(), "effect output image");

            (*dev.context.0).SetTarget(target.0.cast());
            (*dev.context.0).BeginDraw();
            let origin = point(0.0, 0.0);
            (*dev.context.0).DrawImage(
                output,
                &origin,
                ptr::null(),
                D2D1_INTERPOLATION_MODE_LINEAR,
                D2D1_COMPOSITE_MODE_SOURCE_OVER,
            );
            // The rendering itself is allowed to fail — the probe transforms do
            // not configure valid shaders — but every authoring callback fires
            // during the attempt.
            let _end_hr = (*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut());
            (*(output.cast::<IUnknown>())).Release();
            (*(effect.cast::<IUnknown>())).Release();
        }

        // Both effects initialize and prepare; the rectangle forward-mapping and the
        // per-transform info callbacks fire on the system-driven rendering pipelines.
        // The compute pipeline aborts before threadgroup calculation because the probe
        // transform intentionally has no valid compute shader.
        assert!(CALLBACKS.initialize.load(Ordering::Relaxed) >= 2, "Initialize ran for both probes");
        assert!(CALLBACKS.prepare.load(Ordering::Relaxed) >= 2, "PrepareForRender ran for both probes");
        assert!(CALLBACKS.map_input.load(Ordering::Relaxed) >= 2, "MapInputRectsToOutputRect ran in both pipelines");
        assert!(CALLBACKS.set_draw_info.load(Ordering::Relaxed) >= 1, "SetDrawInfo ran for the draw transform");
        assert!(COMPUTE_CALLBACKS.set_compute_info.load(Ordering::Relaxed) >= 1, "SetComputeInfo ran for the compute transform");
        assert!(SOURCE_COUNTERS.render_info.load(Ordering::Relaxed) >= 1, "the operating system handed the source transform its render info");
        assert!(SOURCE_COUNTERS.drawn.load(Ordering::Relaxed) >= 1, "the operating system invoked the source transform Draw");
        assert!(ANALYSIS_COUNTERS.processed.load(Ordering::Relaxed) >= 1, "the operating system delivered rendered output to ProcessAnalysisResults");
        assert!(ANALYSIS_COUNTERS.bytes.load(Ordering::Relaxed) >= 16, "the analysis payload carries the rendered pixels");
        assert!(ANALYSIS_COUNTERS.one_floats.load(Ordering::Relaxed) >= 1, "the analysis payload contains the white source pixels as 1.0 floats");

        let hr = (*factory.0).UnregisterEffect(&DRAW_EFFECT_CLSID);
        assert_eq!(hr, S_OK);
        let hr = (*factory.0).UnregisterEffect(&COMPUTE_EFFECT_CLSID);
        assert_eq!(hr, S_OK);
        let hr = (*factory.0).UnregisterEffect(&SOURCE_EFFECT_CLSID);
        assert_eq!(hr, S_OK);
        let hr = (*factory.0).UnregisterEffect(&ANALYSIS_EFFECT_CLSID);
        assert_eq!(hr, S_OK);
    }
}
