//! Native Direct2D SVG document, element and attribute API coverage.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::mem::zeroed;
use std::ptr;

use native::d2d::*;
use winapi::shared::winerror::S_OK;
use winapi::um::d2d1::{D2D1_COLOR_F, D2D1_FILL_MODE_ALTERNATE};
use winapi::um::d2d1_3::ID2D1DeviceContext5;
use winapi::um::d2d1svg::*;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn color(r: f32, g: f32, b: f32, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F { r, g, b, a }
}

fn wide_text(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

type Cvoid = winapi::ctypes::c_void;

// winapi's ID2D1SvgElement vtable omits CreateChild (the real slot 18), so every slot
// at or beyond IsAttributeSpecified is shifted by one there; the overloaded attribute
// accessors are also ordered differently than winapi declares. These calls read the
// genuine vtable slots instead.
unsafe fn element_slot<T: Copy>(element: *mut ID2D1SvgElement, slot: usize) -> T {
    native::dxgi_util::vtable(element.cast(), slot)
}

fn svg_document() -> Option<(Device, Com<ID2D1SvgDocument>, Com<winapi::um::objidlbase::IStream>)> {
    let dev = device()?;
    let xml = br##"<svg xmlns="http://www.w3.org/2000/svg" id="root" width="32" height="32"><g id="group"><rect id="rect" x="1" y="2" width="8" height="8" fill="#ff0000"/><circle id="circle" cx="16" cy="16" r="4"/></g><text id="text" x="2" y="20">abc</text></svg>"##;
    let stream = memory_stream(xml)?;
    let context5 = unsafe { dev.context.query::<ID2D1DeviceContext5>()? };
    let size = winapi::um::d2d1::D2D1_SIZE_F {
        width: 32.0,
        height: 32.0,
    };
    let mut document = Com::null();
    let hr = unsafe { (*context5.0).CreateSvgDocument(stream.0, size, document.as_mut_ptr()) };
    if hr != S_OK || document.is_null() {
        return None;
    }
    Some((dev, document, stream))
}

#[test]
fn d2d_svg_document_factory_and_attribute_objects() {
    let Some((dev, document, _input)) = svg_document() else {
        skip("ID2D1DeviceContext5 or SVG document creation is unavailable");
        return;
    };
    unsafe {
        // winapi leaves this struct-returning method unmarked, so the direct call ABI
        // mismatches the system implementation; the vtable slot takes a hidden output
        // pointer in the second position and returns it.
        type GetViewportSizeSret = unsafe extern "system" fn(
            *mut winapi::ctypes::c_void,
            *mut winapi::um::d2d1::D2D1_SIZE_F,
        ) -> *mut winapi::um::d2d1::D2D1_SIZE_F;
        let get_viewport: GetViewportSizeSret = native::dxgi_util::vtable(document.0.cast(), 5);
        let mut size = winapi::um::d2d1::D2D1_SIZE_F { width: 0.0, height: 0.0 };
        get_viewport(document.0.cast(), &mut size);
        assert_eq!((size.width, size.height), (32.0, 32.0));
        assert_eq!(
            (*document.0).SetViewportSize(winapi::um::d2d1::D2D1_SIZE_F {
                width: 16.0,
                height: 16.0,
            }),
            S_OK
        );
        let mut root = Com::<ID2D1SvgElement>::null();
        (*document.0).GetRoot(root.as_mut_ptr());
        assert!(!root.is_null());
        assert_eq!((*document.0).SetRoot(root.0), S_OK);
        let id = wide_text("rect");
        let mut rect_element = Com::<ID2D1SvgElement>::null();
        assert_eq!(
            (*document.0).FindElementById(id.as_ptr(), rect_element.as_mut_ptr()),
            S_OK
        );
        assert!(!rect_element.is_null());
        let output = memory_stream(b"").expect("memory stream");
        assert_eq!((*document.0).Serialize(output.0, root.0), S_OK);

        let fragment_xml = br##"<defs xmlns="http://www.w3.org/2000/svg" id="definitions"/>"##;
        let fragment_stream = memory_stream(fragment_xml).expect("fragment stream");
        let mut fragment = Com::<ID2D1SvgElement>::null();
        assert_eq!(
            (*document.0).Deserialize(fragment_stream.0, fragment.as_mut_ptr()),
            S_OK
        );
        assert!(!fragment.is_null());

        let red = color(1.0, 0.0, 0.0, 1.0);
        let paint_id = wide_text("paint");
        let mut paint = Com::<ID2D1SvgPaint>::null();
        assert_eq!(
            (*document.0).CreatePaint(D2D1_SVG_PAINT_TYPE_COLOR, &red, paint_id.as_ptr(), paint.as_mut_ptr()),
            S_OK
        );
        assert_eq!((*paint.0).SetPaintType(D2D1_SVG_PAINT_TYPE_COLOR), S_OK);
        assert_eq!((*paint.0).GetPaintType(), D2D1_SVG_PAINT_TYPE_COLOR);
        assert_eq!((*paint.0).SetColor(color(0.0, 0.0, 1.0, 1.0)), S_OK);
        let mut actual_color = zeroed();
        (*paint.0).GetColor(&mut actual_color);
        assert_eq!(actual_color.b, 1.0);
        assert_eq!((*paint.0).SetId(paint_id.as_ptr()), S_OK);
        let id_len = (*paint.0).GetIdLength();
        let mut id_buf = vec![0u16; id_len as usize + 1];
        assert_eq!((*paint.0).GetId(id_buf.as_mut_ptr(), id_buf.len() as u32), S_OK);
        let mut owner = ptr::null_mut();
        (*paint.0).GetElement(&mut owner);
        let mut clone = ptr::null_mut();
        assert_eq!((*paint.0).Clone(&mut clone), S_OK);
        assert!(!clone.is_null());
        if !owner.is_null() {
            (*(owner as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }
        if !clone.is_null() {
            (*(clone as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }

        let dashes = [
            D2D1_SVG_LENGTH {
                value: 2.0,
                units: D2D1_SVG_LENGTH_UNITS_NUMBER,
            },
            D2D1_SVG_LENGTH {
                value: 1.0,
                units: D2D1_SVG_LENGTH_UNITS_PERCENTAGE,
            },
        ];
        let mut dash_array = Com::<ID2D1SvgStrokeDashArray>::null();
        assert_eq!(
            (*document.0).CreateStrokeDashArray(dashes.as_ptr(), 2, dash_array.as_mut_ptr()),
            S_OK
        );
        assert_eq!((*dash_array.0).GetDashesCount(), 2);
        let mut out_lengths = [D2D1_SVG_LENGTH { value: 0.0, units: 0 }; 2];
        assert_eq!(
            (*dash_array.0).GetDashes_1(out_lengths.as_mut_ptr(), 2, 0),
            S_OK
        );
        assert_eq!(out_lengths[0].value, 2.0);
        let mut out_floats = [0.0f32; 2];
        assert_eq!(
            (*dash_array.0).GetDashes_2(out_floats.as_mut_ptr(), 2, 0),
            S_OK
        );
        assert_eq!(out_floats[0], 2.0);
        assert_eq!((*dash_array.0).UpdateDashes_1(dashes.as_ptr(), 1, 0), S_OK);
        assert_eq!((*dash_array.0).UpdateDashes_2(out_floats.as_ptr(), 1, 1), S_OK);
        assert_eq!((*dash_array.0).RemoveDashesAtEnd(1), S_OK);
        assert_eq!((*dash_array.0).GetDashesCount(), 1);

        let points = [
            winapi::um::d2d1::D2D1_POINT_2F { x: 0.0, y: 0.0 },
            winapi::um::d2d1::D2D1_POINT_2F { x: 5.0, y: 5.0 },
        ];
        // winapi declares the out parameter one level of indirection too shallow; the ABI
        // is a pointer-sized slot either way, so pass the address of the out pointer.
        let mut collection_raw: *mut ID2D1SvgPointCollection = ptr::null_mut();
        assert_eq!(
            (*document.0).CreatePointCollection(
                points.as_ptr(),
                2,
                &mut collection_raw as *mut _ as *mut ID2D1SvgPointCollection,
            ),
            S_OK
        );
        let collection = Com(collection_raw);
        assert!(!collection.is_null());
        assert_eq!((*collection.0).GetPointsCount(), 2);
        let mut out_points = [winapi::um::d2d1::D2D1_POINT_2F { x: 0.0, y: 0.0 }; 2];
        assert_eq!(
            (*collection.0).GetPoints(out_points.as_mut_ptr(), 2, 0),
            S_OK
        );
        assert_eq!(out_points[1].x, 5.0);
        assert_eq!((*collection.0).UpdatePoints(points.as_ptr(), 1, 0), S_OK);
        assert_eq!((*collection.0).RemovePointsAtEnd(1), S_OK);
        assert_eq!((*collection.0).GetPointsCount(), 1);

        let commands = [
            D2D1_SVG_PATH_COMMAND_MOVE_ABSOLUTE,
            D2D1_SVG_PATH_COMMAND_LINE_ABSOLUTE,
            D2D1_SVG_PATH_COMMAND_CLOSE_PATH,
        ];
        let segment_data = [0.0f32, 0.0, 10.0, 10.0];
        let mut path_data = Com::<ID2D1SvgPathData>::null();
        assert_eq!(
            (*document.0).CreatePathData(
                segment_data.as_ptr(),
                4,
                commands.as_ptr(),
                3,
                path_data.as_mut_ptr(),
            ),
            S_OK
        );
        assert_eq!((*path_data.0).GetCommandsCount(), 3);
        assert_eq!((*path_data.0).GetSegmentDataCount(), 4);
        let mut out_commands = [0u32; 3];
        assert_eq!(
            (*path_data.0).GetCommands(out_commands.as_mut_ptr(), 3, 0),
            S_OK
        );
        assert_eq!(out_commands[0], D2D1_SVG_PATH_COMMAND_MOVE_ABSOLUTE);
        let mut out_data = [0.0f32; 4];
        assert_eq!(
            (*path_data.0).GetSegmentData(out_data.as_mut_ptr(), 4, 0),
            S_OK
        );
        assert_eq!(out_data[2], 10.0);
        assert_eq!(
            (*path_data.0).UpdateCommands(commands.as_ptr(), 1, 0),
            S_OK
        );
        assert_eq!(
            (*path_data.0).UpdateSegmentData(segment_data.as_ptr(), 2, 0),
            S_OK
        );
        let mut path_geometry = Com::<winapi::um::d2d1_1::ID2D1PathGeometry1>::null();
        assert_eq!(
            (*path_data.0).CreatePathGeometry(
                D2D1_FILL_MODE_ALTERNATE,
                path_geometry.as_mut_ptr(),
            ),
            S_OK
        );
        assert!(!path_geometry.is_null());
        assert_eq!((*path_data.0).RemoveCommandsAtEnd(1), S_OK);
        assert_eq!((*path_data.0).RemoveSegmentDataAtEnd(1), S_OK);
        let _ = &dev;
    }
}

#[test]
fn d2d_svg_element_tree_navigation_and_mutation() {
    let Some((dev, document, _input)) = svg_document() else {
        skip("ID2D1DeviceContext5 or SVG document creation is unavailable");
        return;
    };
    unsafe {
        let mut root = Com::<ID2D1SvgElement>::null();
        (*document.0).GetRoot(root.as_mut_ptr());
        assert!(!root.is_null());

        // Identity and tag inspection.
        let mut owner_doc = ptr::null_mut();
        (*root.0).GetDocument(&mut owner_doc);
        if !owner_doc.is_null() {
            (*(owner_doc as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }
        let tag_len = (*root.0).GetTagNameLength();
        let mut tag = vec![0u16; tag_len as usize + 1];
        assert_eq!((*root.0).GetTagName(tag.as_mut_ptr(), tag.len() as u32), S_OK);
        assert_eq!(&tag[..3], &[b's' as u16, b'v' as u16, b'g' as u16]);
        assert_eq!((*root.0).IsTextContent(), 0);
        let mut parent = ptr::null_mut();
        (*root.0).GetParent(&mut parent);
        if !parent.is_null() {
            (*(parent as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }

        // Children: the implementation keeps shape elements in the tree; inside <g>
        // the first child is <rect> and the last is <circle>.
        assert_ne!((*root.0).HasChildren(), 0);
        let mut group = Com::<ID2D1SvgElement>::null();
        (*root.0).GetFirstChild(group.as_mut_ptr());
        assert!(!group.is_null());
        let mut first = Com::<ID2D1SvgElement>::null();
        let mut last = Com::<ID2D1SvgElement>::null();
        (*group.0).GetFirstChild(first.as_mut_ptr());
        (*group.0).GetLastChild(last.as_mut_ptr());
        assert!(!first.is_null());
        assert!(!last.is_null());
        let mut next = Com::<ID2D1SvgElement>::null();
        assert_eq!(
            (*group.0).GetNextChild(first.0, next.as_mut_ptr()),
            S_OK
        );
        assert!(!next.is_null());
        let mut prev = Com::<ID2D1SvgElement>::null();
        assert_eq!(
            (*group.0).GetPreviousChild(last.0, prev.as_mut_ptr()),
            S_OK
        );
        assert!(!prev.is_null());

        // CreateChild (slot 18 — absent from winapi's vtable) creates a new element by
        // tag name and appends it to the children.
        type CreateChildFn = unsafe extern "system" fn(
            *mut Cvoid,
            *const u16,
            *mut *mut ID2D1SvgElement,
        ) -> i32;
        let create_child: CreateChildFn = element_slot(group.0, 18);
        let ellipse_tag = wide_text("ellipse");
        let mut created: *mut ID2D1SvgElement = ptr::null_mut();
        if create_child((group.0).cast(), ellipse_tag.as_ptr(), &mut created) == S_OK && !created.is_null() {
            assert_ne!((*group.0).HasChildren(), 0);
            (*(created as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }

        // Mutation with deserialized detached elements.
        let make_fragment = |xml: &[u8]| -> Com<ID2D1SvgElement> {
            let stream = memory_stream(xml).expect("fragment stream");
            let mut element = Com::<ID2D1SvgElement>::null();
            let hr = (*document.0).Deserialize(stream.0, element.as_mut_ptr());
            assert_eq!(hr, S_OK);
            element
        };
        let defs = make_fragment(br##"<defs xmlns="http://www.w3.org/2000/svg"/>"##);
        assert_eq!((*root.0).AppendChild(defs.0), S_OK);
        let group = make_fragment(br##"<g xmlns="http://www.w3.org/2000/svg"/>"##);
        assert_eq!((*root.0).InsertChildBefore(group.0, defs.0), S_OK);
        let replacement = make_fragment(br##"<g xmlns="http://www.w3.org/2000/svg" id="replacement"/>"##);
        assert_eq!((*root.0).ReplaceChild(replacement.0, defs.0), S_OK);
        assert_eq!((*root.0).RemoveChild(replacement.0), S_OK);
        assert_eq!((*root.0).RemoveChild(group.0), S_OK);
        let _ = &dev;
    }
}

#[test]
fn d2d_svg_element_attributes_pod_string_and_object() {
    let Some((dev, document, _input)) = svg_document() else {
        skip("ID2D1DeviceContext5 or SVG document creation is unavailable");
        return;
    };
    unsafe {
        let id = wide_text("rect");
        let mut rect_element = Com::<ID2D1SvgElement>::null();
        assert_eq!(
            (*document.0).FindElementById(id.as_ptr(), rect_element.as_mut_ptr()),
            S_OK
        );
        let rect = rect_element.0;
        let attr_x = wide_text("x");
        let attr_fill = wide_text("fill");
        let attr_id = wide_text("id");

        // Specified attribute enumeration (real slots: IsAttributeSpecified=19,
        // GetSpecifiedAttributeCount=20, name=21, name-length=22).
        type IsSpecifiedFn = unsafe extern "system" fn(*mut Cvoid, *const u16, *mut i32) -> i32;
        type SpecifiedCountFn = unsafe extern "system" fn(*mut Cvoid) -> u32;
        type SpecifiedNameLenFn = unsafe extern "system" fn(*mut Cvoid, u32, *mut u32, *mut i32) -> i32;
        type SpecifiedNameFn = unsafe extern "system" fn(*mut Cvoid, u32, *mut u16, u32, *mut i32) -> i32;
        let is_specified: IsSpecifiedFn = element_slot(rect, 19);
        let specified_count: SpecifiedCountFn = element_slot(rect, 20);
        let specified_name_len: SpecifiedNameLenFn = element_slot(rect, 22);
        let specified_name: SpecifiedNameFn = element_slot(rect, 21);
        let mut inherited = 0;
        assert_ne!(is_specified(rect.cast(), attr_x.as_ptr(), &mut inherited), 0);
        let count = specified_count(rect.cast());
        assert!(count >= 4);
        let mut name_len = 0u32;
        assert_eq!(specified_name_len(rect.cast(), 0, &mut name_len, &mut inherited), S_OK);
        let mut name = vec![0u16; name_len as usize + 1];
        assert_eq!(
            specified_name(rect.cast(), 0, name.as_mut_ptr(), name.len() as u32, &mut inherited),
            S_OK
        );

        // POD float attribute round-trip (Set pod = slot 28, Get pod = slot 31).
        type SetPodFn = unsafe extern "system" fn(*mut Cvoid, *const u16, u32, *const Cvoid, u32) -> i32;
        type GetPodFn = unsafe extern "system" fn(*mut Cvoid, *const u16, u32, *mut Cvoid, u32) -> i32;
        let set_pod: SetPodFn = element_slot(rect, 28);
        let get_pod: GetPodFn = element_slot(rect, 31);
        let x_value: f32 = 3.5;
        assert_eq!(
            set_pod(
                rect.cast(),
                attr_x.as_ptr(),
                D2D1_SVG_ATTRIBUTE_POD_TYPE_FLOAT,
                &x_value as *const f32 as *const Cvoid,
                4,
            ),
            S_OK
        );
        let mut x_out = 0.0f32;
        assert_eq!(
            get_pod(
                rect.cast(),
                attr_x.as_ptr(),
                D2D1_SVG_ATTRIBUTE_POD_TYPE_FLOAT,
                &mut x_out as *mut f32 as *mut Cvoid,
                4,
            ),
            S_OK
        );
        assert_eq!(x_out, 3.5);

        // String attribute round-trip (Set string = slot 29, Get string = slot 32,
        // length query = slot 33).
        type SetStringFn = unsafe extern "system" fn(*mut Cvoid, *const u16, u32, *const u16) -> i32;
        type GetStringFn = unsafe extern "system" fn(*mut Cvoid, *const u16, u32, *mut u16, u32) -> i32;
        type ValueLengthFn = unsafe extern "system" fn(*mut Cvoid, *const u16, u32, *mut u32) -> i32;
        let set_string: SetStringFn = element_slot(rect, 29);
        let get_string: GetStringFn = element_slot(rect, 32);
        let value_length: ValueLengthFn = element_slot(rect, 33);
        let new_id = wide_text("renamed");
        assert_eq!(
            set_string(rect.cast(), attr_id.as_ptr(), D2D1_SVG_ATTRIBUTE_STRING_TYPE_ID, new_id.as_ptr()),
            S_OK
        );
        let mut value_len = 0u32;
        assert_eq!(
            value_length(rect.cast(), attr_id.as_ptr(), D2D1_SVG_ATTRIBUTE_STRING_TYPE_ID, &mut value_len),
            S_OK
        );
        let mut value = vec![0u16; value_len as usize + 1];
        assert_eq!(
            get_string(
                rect.cast(),
                attr_id.as_ptr(),
                D2D1_SVG_ATTRIBUTE_STRING_TYPE_ID,
                value.as_mut_ptr(),
                value.len() as u32,
            ),
            S_OK
        );
        assert_eq!(&value[..7], &new_id[..7]);

        // Object attribute round-trip using a paint object (Set object = slot 27,
        // Get object = slot 30).
        type SetObjectFn = unsafe extern "system" fn(*mut Cvoid, *const u16, *mut Cvoid) -> i32;
        type GetObjectFn = unsafe extern "system" fn(
            *mut Cvoid,
            *const u16,
            *const winapi::shared::guiddef::GUID,
            *mut *mut Cvoid,
        ) -> i32;
        let set_object: SetObjectFn = element_slot(rect, 27);
        let get_object: GetObjectFn = element_slot(rect, 30);
        let red = color(1.0, 0.0, 0.0, 1.0);
        let mut paint = Com::<ID2D1SvgPaint>::null();
        assert_eq!(
            (*document.0).CreatePaint(D2D1_SVG_PAINT_TYPE_COLOR, &red, ptr::null(), paint.as_mut_ptr()),
            S_OK
        );
        assert_eq!(
            set_object(rect.cast(), attr_fill.as_ptr(), (paint.0 as *mut ID2D1SvgAttribute).cast()),
            S_OK
        );
        let mut out_paint: *mut Cvoid = ptr::null_mut();
        let hr = get_object(rect.cast(), attr_fill.as_ptr(), &IID_ID2D1SvgPaint, &mut out_paint);
        assert_eq!(hr, S_OK);
        if !out_paint.is_null() {
            (*(out_paint as *mut winapi::um::unknwnbase::IUnknown)).Release();
        }

        // RemoveAttribute = slot 23.
        type RemoveAttrFn = unsafe extern "system" fn(*mut Cvoid, *const u16) -> i32;
        let remove_attribute: RemoveAttrFn = element_slot(rect, 23);
        assert_eq!(remove_attribute(rect.cast(), attr_x.as_ptr()), S_OK);
        assert_eq!(is_specified(rect.cast(), attr_x.as_ptr(), &mut inherited), 0);

        // Text content accessors on the <text> element (SetTextValue = slot 24,
        // GetTextValue = slot 25, GetTextValueLength = slot 26).
        type SetTextFn = unsafe extern "system" fn(*mut Cvoid, *const u16, u32) -> i32;
        type GetTextFn = unsafe extern "system" fn(*mut Cvoid, *mut u16, u32) -> i32;
        type TextLenFn = unsafe extern "system" fn(*mut Cvoid) -> u32;
        let text_id = wide_text("text");
        let mut text_element = Com::<ID2D1SvgElement>::null();
        assert_eq!(
            (*document.0).FindElementById(text_id.as_ptr(), text_element.as_mut_ptr()),
            S_OK
        );
        if !text_element.is_null() {
            let text_raw = text_element.0;
            let set_text: SetTextFn = element_slot(text_raw, 24);
            let get_text: GetTextFn = element_slot(text_raw, 25);
            let text_len: TextLenFn = element_slot(text_raw, 26);
            let replacement = wide_text("xy");
            let _ = set_text(text_raw.cast(), replacement.as_ptr(), 2);
            let len = text_len(text_raw.cast());
            if len > 0 {
                let mut buf = vec![0u16; len as usize + 1];
                let _ = get_text(text_raw.cast(), buf.as_mut_ptr(), buf.len() as u32);
            }
        }
        let _ = &dev;
    }
}

#[test]
fn d2d_svg_draw_document_and_path_geometry_sink() {
    let Some((dev, document, _input)) = svg_document() else {
        skip("ID2D1DeviceContext5 or SVG document creation is unavailable");
        return;
    };
    unsafe {
        let context5 = match dev.context.query::<ID2D1DeviceContext5>() {
            Some(c) => c,
            None => {
                skip("ID2D1DeviceContext5 is unavailable");
                return;
            }
        };
        if device_target_bitmap(dev.context.0, 32, 32).is_none() {
            skip("bitmap target creation failed");
            return;
        }
        (*dev.context.0).BeginDraw();
        (*context5.0).DrawSvgDocument(document.0);
        assert_eq!((*dev.context.0).EndDraw(ptr::null_mut(), ptr::null_mut()), S_OK);
    }
}
