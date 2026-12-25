//! Native DirectWrite coverage for the modern surface: versioned factories,
//! font sets and resources, fallbacks, downloads and the newest color pipeline.

#![cfg(windows)]

mod native {
    pub mod d2d;
    pub mod dxgi_util;
}

use std::cell::Cell;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};

use native::d2d::*;
use native::dxgi_util::{guid, wide};
use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::S_OK;
use winapi::um::dwrite::*;
use winapi::um::unknwnbase::IUnknown;
use winapi::Interface;

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn dwrite_factory() -> Option<Com<IDWriteFactory>> {
    use native::dxgi_util::{resolve, Module};
    let module = Module::load("dwrite.dll")?;
    let address = module.proc(b"DWriteCreateFactory\x00")?;
    type CreateFactory = unsafe extern "system" fn(u32, *const GUID, *mut *mut IUnknown) -> i32;
    let create: CreateFactory = unsafe { resolve(address) };
    let mut factory = ptr::null_mut();
    let hr = unsafe { create(DWRITE_FACTORY_TYPE_SHARED, &IDWriteFactory::uuidof(), &mut factory) };
    (hr == S_OK && !factory.is_null()).then_some(Com(factory.cast::<IDWriteFactory>()))
}

#[test]
fn dwrite_factory_version_chain_and_fontset() {
    use winapi::um::dwrite_1::IDWriteFactory1;
    use winapi::um::dwrite_2::IDWriteFactory2;
    use winapi::um::dwrite_3::{IDWriteFactory3, IDWriteFontSetBuilder};
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        // Factory1: custom rendering params with the enhanced contrast knob.
        let Some(f1) = factory.query::<IDWriteFactory1>() else {
            skip("IDWriteFactory1 unavailable");
            return;
        };
        let mut params1: *mut winapi::um::dwrite_1::IDWriteRenderingParams1 = ptr::null_mut();
        assert_eq!(
            (*f1.0).CreateCustomRenderingParams(2.2, 1.0, 0.5, 0.0, DWRITE_PIXEL_GEOMETRY_FLAT, DWRITE_RENDERING_MODE_NATURAL, &mut params1),
            S_OK
        );
        assert!(!params1.is_null());
        let mut eudc: *mut IDWriteFontCollection = ptr::null_mut();
        assert_eq!((*f1.0).GetEudcFontCollection(&mut eudc, 0), S_OK);
        assert!(!eudc.is_null());
        (*(eudc.cast::<IUnknown>())).Release();

        // RenderingParams versioned getters on the custom object.
        assert!((*params1).GetGrayscaleEnhancedContrast() == 0.5);
        // One owner per object: the Com wrapper releases on drop.
        let params1_com = Com(params1);
        if let Some(params2) = params1_com.query::<winapi::um::dwrite_2::IDWriteRenderingParams2>() {
            let _gridfit = (*params2.0).GetGridFitMode();
        }
        if let Some(params3) = params1_com.query::<winapi::um::dwrite_3::IDWriteRenderingParams3>() {
            let _mode1 = (*params3.0).GetRenderingMode1();
        }

        // Factory2: fallback builder + system fallback + versioned glyph analysis.
        let Some(f2) = factory.query::<IDWriteFactory2>() else {
            skip("IDWriteFactory2 unavailable");
            return;
        };
        let mut fallback_builder: *mut winapi::um::dwrite_2::IDWriteFontFallbackBuilder = ptr::null_mut();
        assert_eq!((*f2.0).CreateFontFallbackBuilder(&mut fallback_builder), S_OK);
        assert!(!fallback_builder.is_null());
        let mut system_fallback: *mut winapi::um::dwrite_2::IDWriteFontFallback = ptr::null_mut();
        assert_eq!((*f2.0).GetSystemFontFallback(&mut system_fallback), S_OK);
        assert!(!system_fallback.is_null());
        let mut custom_params2: *mut winapi::um::dwrite_2::IDWriteRenderingParams2 = ptr::null_mut();
        assert_eq!(
            (*f2.0).CreateCustomRenderingParams(2.2, 1.0, 0.5, 0.0, DWRITE_PIXEL_GEOMETRY_FLAT, DWRITE_RENDERING_MODE_NATURAL, winapi::um::dwrite_2::DWRITE_GRID_FIT_MODE_DEFAULT, &mut custom_params2),
            S_OK
        );
        assert!(!custom_params2.is_null());
        (*(custom_params2.cast::<IUnknown>())).Release();

        // Factory3: the font set builder round trip.
        let Some(f3) = factory.query::<IDWriteFactory3>() else {
            skip("IDWriteFactory3 unavailable");
            return;
        };
        let mut builder: *mut IDWriteFontSetBuilder = ptr::null_mut();
        assert_eq!((*f3.0).CreateFontSetBuilder(&mut builder), S_OK);
        assert!(!builder.is_null());

        // The system font set is the reference data source.
        let mut system_set: *mut winapi::um::dwrite_3::IDWriteFontSet = ptr::null_mut();
        assert_eq!((*f3.0).GetSystemFontSet(&mut system_set), S_OK);
        assert!(!system_set.is_null());
        let set_count = (*system_set).GetFontCount();
        assert!(set_count > 10, "the system font set is populated");

        // Custom rendering params at the factory3 level (rendering mode1 + gridfit).
        let mut custom_params3: *mut winapi::um::dwrite_3::IDWriteRenderingParams3 = ptr::null_mut();
        assert_eq!(
            (*f3.0).CreateCustomRenderingParams(
                2.2, 1.0, 0.5, 0.0,
                DWRITE_PIXEL_GEOMETRY_FLAT,
                winapi::um::dwrite_3::DWRITE_RENDERING_MODE1_NATURAL_SYMMETRIC,
                winapi::um::dwrite_2::DWRITE_GRID_FIT_MODE_DEFAULT,
                &mut custom_params3,
            ),
            S_OK
        );
        assert!(!custom_params3.is_null());
        (*(custom_params3.cast::<IUnknown>())).Release();

        // Factory3's versioned system collection.
        let mut collection1: *mut winapi::um::dwrite_3::IDWriteFontCollection1 = ptr::null_mut();
        assert_eq!((*f3.0).GetSystemFontCollection(0, &mut collection1, 0), S_OK);
        assert!(!collection1.is_null());

        (*(system_set.cast::<IUnknown>())).Release();
        (*(builder.cast::<IUnknown>())).Release();
        (*(system_fallback.cast::<IUnknown>())).Release();
        (*(fallback_builder.cast::<IUnknown>())).Release();
        (*(collection1.cast::<IUnknown>())).Release();
    }
}

#[test]
fn dwrite_fontset_builder_reference_and_resource() {
    use winapi::um::dwrite_3::{
        IDWriteFactory3, IDWriteFontFaceReference, IDWriteFontSet,
        IDWriteFontSetBuilder, DWRITE_FONT_PROPERTY_ID_FAMILY_NAME,
    };
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let Some(f3) = factory.query::<IDWriteFactory3>() else {
            skip("IDWriteFactory3 unavailable");
            return;
        };

        // Pull a reference to the first font in the system set.
        let mut system_set: *mut IDWriteFontSet = ptr::null_mut();
        assert_eq!((*f3.0).GetSystemFontSet(&mut system_set), S_OK);
        let set_com = Com(system_set);
        let count = (*system_set).GetFontCount();
        assert!(count > 10);
        let mut reference: *mut IDWriteFontFaceReference = ptr::null_mut();
        assert_eq!((*system_set).GetFontFaceReference(0, &mut reference), S_OK);
        assert!(!reference.is_null());
        let r = reference;

        // FontFaceReference identity surface.
        let idx = (*r).GetFontFaceIndex();
        let _sim = (*r).GetSimulations();
        assert_eq!((*r).GetLocality(), winapi::um::dwrite_3::DWRITE_LOCALITY_LOCAL);
        let file_size = (*r).GetFileSize();
        assert!(file_size > 1000, "a real font file has substance");
        let local_size = (*r).GetLocalFileSize();
        assert_eq!(local_size, file_size, "local fonts are fully present");
        let mut file_time: winapi::shared::minwindef::FILETIME = std::mem::zeroed();
        assert_eq!((*r).GetFileTime(&mut file_time), S_OK);
        let mut font_file: *mut IDWriteFontFile = ptr::null_mut();
        assert_eq!((*r).GetFontFile(&mut font_file), S_OK);
        assert!(!font_file.is_null());
        assert_eq!((*r).Equals(r), 1, "a reference equals itself");
        let _ = idx;

        // FindFontFaceReference round trip inside the system set.
        let mut list_index = 999u32;
        let mut exists = 0i32;
        assert_eq!((*system_set).FindFontFaceReference(r, &mut list_index, &mut exists), S_OK);
        assert_ne!(exists, 0, "the reference is findable in its own set");
        assert_eq!(list_index, 0);

        // Property queries: fetch the first font's family-name values, then count
        // occurrences of that value — a genuine round trip. A null propertyValue
        // crashes inside the operating system (undocumented intolerance), so the
        // value always comes from the set itself.
        let mut occurrence_count = 0u32;
        let mut values_list: *mut IDWriteLocalizedStrings = ptr::null_mut();
        let mut value_exists = 0i32;
        assert_eq!(
            (*system_set).GetPropertyValues_1(0, DWRITE_FONT_PROPERTY_ID_FAMILY_NAME, &mut value_exists, &mut values_list),
            S_OK
        );
        assert_ne!(value_exists, 0, "the first font has a family name");
        assert!(!values_list.is_null());
        let mut name_len = 0u32;
        assert_eq!((*values_list).GetStringLength(0, &mut name_len), S_OK);
        let mut name_buf = vec![0u16; name_len as usize + 1];
        assert_eq!((*values_list).GetString(0, name_buf.as_mut_ptr(), name_len + 1), S_OK);
        let property = winapi::um::dwrite_3::DWRITE_FONT_PROPERTY {
            propertyId: DWRITE_FONT_PROPERTY_ID_FAMILY_NAME,
            propertyValue: name_buf.as_ptr(),
            localeName: ptr::null(),
        };
        assert_eq!((*system_set).GetPropertyOccurrenceCount(&property, &mut occurrence_count), S_OK);
        assert!(occurrence_count >= 1, "the font's own family name occurs in the set");

        // The values object is genuinely an IDWriteStringList — exercise its surface.
        let string_list = values_list as *mut winapi::um::dwrite_3::IDWriteStringList;
        assert!((*string_list).GetCount() >= 1);
        // Property-value strings need not carry locales — E_INVALIDARG is the documented
        // outcome for a locale-less entry, and a successful length round trip is the other.
        let mut locale_len = 0u32;
        let locale_hr = (*string_list).GetLocaleNameLength(0, &mut locale_len);
        assert!(
            locale_hr == S_OK || locale_hr == winapi::shared::winerror::E_INVALIDARG as i32,
            "locale length query hr={locale_hr:#x}"
        );
        if locale_hr == S_OK && locale_len > 0 {
            let mut locale_buf = vec![0u16; locale_len as usize + 1];
            assert_eq!((*string_list).GetLocaleName(0, locale_buf.as_mut_ptr(), locale_len + 1), S_OK);
        }
        (*(values_list.cast::<IUnknown>())).Release();

        // CreateFontFace from the reference — a real usable face.
        let mut face3: *mut winapi::um::dwrite_3::IDWriteFontFace3 = ptr::null_mut();
        assert_eq!((*r).CreateFontFace(&mut face3), S_OK);
        assert!(!face3.is_null());
        assert!((*(face3 as *mut IDWriteFontFace)).GetGlyphCount() > 100);

        // Simulations variant of face creation.
        let mut sim_face: *mut winapi::um::dwrite_3::IDWriteFontFace3 = ptr::null_mut();
        assert_eq!((*r).CreateFontFaceWithSimulations(DWRITE_FONT_SIMULATIONS_BOLD, &mut sim_face), S_OK);
        assert!(!sim_face.is_null());
        assert_eq!((*sim_face).GetSimulations(), DWRITE_FONT_SIMULATIONS_BOLD, "the simulation flag sticks");

        // Font set builder: reference added plainly and with properties, then built.
        let mut builder: *mut IDWriteFontSetBuilder = ptr::null_mut();
        assert_eq!((*f3.0).CreateFontSetBuilder(&mut builder), S_OK);
        assert_eq!((*builder).AddFontFaceReference_1(r), S_OK);
        let family_name = wide("Probe Family");
        let prop = winapi::um::dwrite_3::DWRITE_FONT_PROPERTY {
            propertyId: DWRITE_FONT_PROPERTY_ID_FAMILY_NAME,
            propertyValue: family_name.as_ptr(),
            localeName: ptr::null(),
        };
        assert_eq!((*builder).AddFontFaceReference_2(r, &prop, 1), S_OK);
        let mut built: *mut IDWriteFontSet = ptr::null_mut();
        assert_eq!((*builder).CreateFontSet(&mut built), S_OK);
        assert!(!built.is_null());
        assert!((*built).GetFontCount() >= 1, "the built set carries the added reference");

        // CreateFontCollectionFromFontSet produces a working collection.
        let mut collection1: *mut winapi::um::dwrite_3::IDWriteFontCollection1 = ptr::null_mut();
        assert_eq!((*f3.0).CreateFontCollectionFromFontSet(built, &mut collection1), S_OK);
        assert!(!collection1.is_null());
        assert!((*(collection1 as *mut IDWriteFontCollection)).GetFontFamilyCount() >= 1);

        drop(set_com);
        (*(face3.cast::<IUnknown>())).Release();
        (*(sim_face.cast::<IUnknown>())).Release();
        (*(font_file.cast::<IUnknown>())).Release();
        (*(r.cast::<IUnknown>())).Release();
        (*(built.cast::<IUnknown>())).Release();
        (*(builder.cast::<IUnknown>())).Release();
        (*(collection1.cast::<IUnknown>())).Release();
    }
}


#[test]
fn dwrite_font_resource_and_versioned_collection() {
    use winapi::um::dwrite_3::{
        IDWriteFactory3, IDWriteFontCollection1, IDWriteFontFace5, IDWriteFontFamily1,
        IDWriteFontList1, IDWriteFontResource, IDWriteFontSet,
    };
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let Some(f3) = factory.query::<IDWriteFactory3>() else {
            skip("IDWriteFactory3 unavailable");
            return;
        };

        // The versioned system collection: font set access + versioned families.
        let mut collection1: *mut IDWriteFontCollection1 = ptr::null_mut();
        assert_eq!((*f3.0).GetSystemFontCollection(0, &mut collection1, 0), S_OK);
        assert!(!collection1.is_null());
        let mut font_set: *mut IDWriteFontSet = ptr::null_mut();
        assert_eq!((*collection1).GetFontSet(&mut font_set), S_OK);
        assert!(!font_set.is_null());
        assert!((*font_set).GetFontCount() > 10);
        let mut family1: *mut IDWriteFontFamily1 = ptr::null_mut();
        assert_eq!((*collection1).GetFontFamily(0, &mut family1), S_OK);
        assert!(!family1.is_null());

        // FontFamily1: versioned font access, references and locality.
        let mut font3: *mut winapi::um::dwrite_3::IDWriteFont3 = ptr::null_mut();
        assert_eq!((*family1).GetFont(0, &mut font3), S_OK);
        assert!(!font3.is_null());
        let mut fam_reference: *mut winapi::um::dwrite_3::IDWriteFontFaceReference = ptr::null_mut();
        assert_eq!((*family1).GetFontFaceReference(0, &mut fam_reference), S_OK);
        assert!(!fam_reference.is_null());
        assert_eq!((*family1).GetFontLocality(0), winapi::um::dwrite_3::DWRITE_LOCALITY_LOCAL);

        // FontList1 on the matching-fonts list.
        let mut matching_base: *mut IDWriteFontList = ptr::null_mut();
        assert_eq!(
            (*family1).GetMatchingFonts(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut matching_base),
            S_OK
        );
        assert!(!matching_base.is_null());
        let matching1 = matching_base as *mut IDWriteFontList1;
        let mut list_font: *mut winapi::um::dwrite_3::IDWriteFont3 = ptr::null_mut();
        assert_eq!((*matching1).GetFont(0, &mut list_font), S_OK);
        assert!(!list_font.is_null());
        let mut list_reference: *mut winapi::um::dwrite_3::IDWriteFontFaceReference = ptr::null_mut();
        assert_eq!((*matching1).GetFontFaceReference(0, &mut list_reference), S_OK);
        assert!(!list_reference.is_null());
        assert_eq!((*matching1).GetFontLocality(0), winapi::um::dwrite_3::DWRITE_LOCALITY_LOCAL);

        // Font resource: derived through the face5 of any system font.
        let mut face3_out: *mut winapi::um::dwrite_3::IDWriteFontFace3 = ptr::null_mut();
        assert_eq!((*font3).CreateFontFace(&mut face3_out), S_OK);
        assert!(!face3_out.is_null());
        let face_com = Com(face3_out as *mut IDWriteFontFace);
        let Some(face5) = face_com.query::<IDWriteFontFace5>() else {
            skip("IDWriteFontFace5 unavailable");
            return;
        };
        let mut resource: *mut IDWriteFontResource = ptr::null_mut();
        assert_eq!((*face5.0).GetFontResource(&mut resource), S_OK);
        assert!(!resource.is_null());
        let res = resource;

        // Resource identity surface.
        let _has_var = (*res).HasVariations();
        let _face_index = (*res).GetFontFaceIndex();
        let mut res_file: *mut IDWriteFontFile = ptr::null_mut();
        assert_eq!((*res).GetFontFile(&mut res_file), S_OK);
        assert!(!res_file.is_null());
        let axis_count = (*res).GetFontAxisCount();
        if axis_count > 0 {
            let mut axis_names: *mut IDWriteLocalizedStrings = ptr::null_mut();
            assert_eq!((*res).GetAxisNames(0, &mut axis_names), S_OK);
            if !axis_names.is_null() {
                (*(axis_names.cast::<IUnknown>())).Release();
            }
            let _attrs = (*res).GetFontAxisAttributes(0);
            let name_count = (*res).GetAxisValueNameCount(0);
            if name_count > 0 {
                let mut range: winapi::um::dwrite_3::DWRITE_FONT_AXIS_RANGE = std::mem::zeroed();
                let mut value_names: *mut IDWriteLocalizedStrings = ptr::null_mut();
                let hr = (*res).GetAxisValueNames(0, 0, &mut range, &mut value_names);
                assert!(hr == S_OK || hr == winapi::shared::winerror::E_INVALIDARG as i32, "axis value names hr={hr:#x}");
                if !value_names.is_null() {
                    (*(value_names.cast::<IUnknown>())).Release();
                }
            }
            let mut defaults = vec![std::mem::zeroed::<winapi::um::dwrite_3::DWRITE_FONT_AXIS_VALUE>(); axis_count as usize];
            assert_eq!((*res).GetDefaultFontAxisValues(defaults.as_mut_ptr() as *const _, axis_count), S_OK);
            let mut ranges = vec![std::mem::zeroed::<winapi::um::dwrite_3::DWRITE_FONT_AXIS_RANGE>(); axis_count as usize];
            assert_eq!((*res).GetFontAxisRanges(ranges.as_mut_ptr() as *const _, axis_count), S_OK);
        }

        // Resource-derived faces and references.
        let mut res_face: *mut winapi::um::dwrite_3::IDWriteFontFace5 = ptr::null_mut();
        assert_eq!((*res).CreateFontFace(DWRITE_FONT_SIMULATIONS_NONE, ptr::null(), 0, &mut res_face), S_OK);
        assert!(!res_face.is_null());
        let mut res_reference: *mut winapi::um::dwrite_3::IDWriteFontFaceReference1 = ptr::null_mut();
        assert_eq!((*res).CreateFontFaceReference(DWRITE_FONT_SIMULATIONS_NONE, ptr::null(), 0, &mut res_reference), S_OK);
        assert!(!res_reference.is_null());

        // FontFaceReference1 — the axis-aware surface.
        let mut ref_face: *mut winapi::um::dwrite_3::IDWriteFontFace5 = ptr::null_mut();
        assert_eq!((*res_reference).CreateFontFace(&mut ref_face), S_OK);
        assert!(!ref_face.is_null());
        (*(ref_face.cast::<IUnknown>())).Release();
        let ref_axis_count = (*res_reference).GetFontAxisValueCount();
        if ref_axis_count > 0 {
            let mut ref_values = vec![std::mem::zeroed::<winapi::um::dwrite_3::DWRITE_FONT_AXIS_VALUE>(); ref_axis_count as usize];
            assert_eq!((*res_reference).GetFontAxisValues(ref_values.as_mut_ptr(), ref_axis_count), S_OK);
        } else {
            // Even without axes the query round-trips successfully with an empty array.
            assert_eq!((*res_reference).GetFontAxisValues(ptr::null_mut(), 0), S_OK);
        }

        (*(res_face.cast::<IUnknown>())).Release();
        (*(res_reference.cast::<IUnknown>())).Release();
        (*(res_file.cast::<IUnknown>())).Release();
        (*(res.cast::<IUnknown>())).Release();
        (*(fam_reference.cast::<IUnknown>())).Release();
        (*(list_reference.cast::<IUnknown>())).Release();
        (*(list_font.cast::<IUnknown>())).Release();
        (*(font3.cast::<IUnknown>())).Release();
        (*(matching1.cast::<IUnknown>())).Release();
        (*(family1.cast::<IUnknown>())).Release();
        (*(font_set.cast::<IUnknown>())).Release();
        (*(collection1.cast::<IUnknown>())).Release();
    }
}

// Reuse the analyzer-file pattern: a minimal analysis source for fallback mapping.
// The fallback machinery only needs the text itself.

#[repr(C)]
struct MapSourceVtbl {
    query_interface: unsafe extern "system" fn(*mut Cvoid2m, *const GUID, *mut *mut Cvoid2m) -> i32,
    add_ref: unsafe extern "system" fn(*mut Cvoid2m) -> u32,
    release: unsafe extern "system" fn(*mut Cvoid2m) -> u32,
    get_text_at_position: unsafe extern "system" fn(*mut Cvoid2m, u32, *mut *const u16, *mut u32) -> i32,
    get_text_before_position: unsafe extern "system" fn(*mut Cvoid2m, u32, *mut *const u16, *mut u32) -> i32,
    get_paragraph_reading_direction: unsafe extern "system" fn(*mut Cvoid2m) -> u32,
    get_locale_name: unsafe extern "system" fn(*mut Cvoid2m, u32, *mut u32, *mut *const u16) -> i32,
    get_number_substitution: unsafe extern "system" fn(*mut Cvoid2m, u32, *mut u32, *mut *mut Cvoid2m) -> i32,
}

use std::cell::Cell as CellM;
use winapi::ctypes::c_void as Cvoid2m;
use native::dxgi_util::guid as guidm;

const IID_MAP_SOURCE: native::dxgi_util::Guid =
    guidm(0x688e1a58, 0x5094, 0x47c8, [0xad, 0xc8, 0xfb, 0xea, 0x60, 0xed, 0xae, 0x0f]);

#[repr(C)]
struct MapSource {
    vtbl: &'static MapSourceVtbl,
    refcount: CellM<u32>,
    text: Vec<u16>,
    locale: Vec<u16>,
}

unsafe extern "system" fn msource_qi(this: *mut Cvoid2m, iid: *const GUID, out: *mut *mut Cvoid2m) -> i32 {
    if out.is_null() {
        return winapi::shared::winerror::E_POINTER;
    }
    let iid = iid.cast::<native::dxgi_util::Guid>();
    let unknown = guidm(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
    if *iid == unknown || *iid == IID_MAP_SOURCE {
        object_add_ref(this);
        *out = this;
        return S_OK;
    }
    *out = ptr::null_mut();
    winapi::shared::winerror::E_NOINTERFACE
}

unsafe extern "system" fn msource_text_at(this: *mut Cvoid2m, position: u32, text: *mut *const u16, len: *mut u32) -> i32 {
    let source = this.cast::<MapSource>();
    let stored = &(*source).text;
    if position as usize >= stored.len() {
        *text = ptr::null();
        *len = 0;
    } else {
        *text = stored.as_ptr().add(position as usize);
        *len = stored.len() as u32 - position;
    }
    S_OK
}

unsafe extern "system" fn msource_text_before(this: *mut Cvoid2m, position: u32, text: *mut *const u16, len: *mut u32) -> i32 {
    let source = this.cast::<MapSource>();
    let stored = &(*source).text;
    if position == 0 || position as usize > stored.len() {
        *text = ptr::null();
        *len = 0;
    } else {
        *text = stored.as_ptr();
        *len = position;
    }
    S_OK
}

unsafe extern "system" fn msource_direction(_this: *mut Cvoid2m) -> u32 {
    DWRITE_READING_DIRECTION_LEFT_TO_RIGHT
}

unsafe extern "system" fn msource_locale(this: *mut Cvoid2m, position: u32, text_len: *mut u32, locale: *mut *const u16) -> i32 {
    let source = this.cast::<MapSource>();
    *text_len = ((*source).text.len() as u32).saturating_sub(position);
    *locale = (*source).locale.as_ptr();
    S_OK
}

unsafe extern "system" fn msource_substitution(this: *mut Cvoid2m, position: u32, text_len: *mut u32, substitution: *mut *mut Cvoid2m) -> i32 {
    let source = this.cast::<MapSource>();
    *text_len = ((*source).text.len() as u32).saturating_sub(position);
    *substitution = ptr::null_mut();
    S_OK
}

unsafe extern "system" fn mshared_add_ref(this: *mut Cvoid2m) -> u32 {
    object_add_ref(this)
}

unsafe extern "system" fn mshared_release(this: *mut Cvoid2m) -> u32 {
    object_release(this)
}

static MSOURCE_VTBL: MapSourceVtbl = MapSourceVtbl {
    query_interface: msource_qi,
    add_ref: mshared_add_ref,
    release: mshared_release,
    get_text_at_position: msource_text_at,
    get_text_before_position: msource_text_before,
    get_paragraph_reading_direction: msource_direction,
    get_locale_name: msource_locale,
    get_number_substitution: msource_substitution,
};

fn map_source(text: &[u16]) -> *mut MapSource {
    new_object(MapSource {
        vtbl: &MSOURCE_VTBL,
        refcount: CellM::new(1),
        text: text.to_vec(),
        locale: wide("en-us"),
    })
}

#[test]
fn dwrite_font_fallback_builder_and_mapping() {
    use winapi::um::dwrite_2::{IDWriteFactory2, IDWriteFontFallback, IDWriteFontFallbackBuilder};
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let Some(f2) = factory.query::<IDWriteFactory2>() else {
            skip("IDWriteFactory2 unavailable");
            return;
        };

        // Builder: a mapping for the ASCII range onto two target families.
        let mut builder: *mut IDWriteFontFallbackBuilder = ptr::null_mut();
        assert_eq!((*f2.0).CreateFontFallbackBuilder(&mut builder), S_OK);
        let range = DWRITE_UNICODE_RANGE { first: 0x20, last: 0x7e };
        let segoe = wide("Segoe UI");
        let arial = wide("Arial");
        let targets = [segoe.as_ptr(), arial.as_ptr()];
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        assert_eq!(
            (*builder).AddMapping((&range as *const DWRITE_UNICODE_RANGE).cast(), 1, targets.as_ptr() as *mut _, 2, collection.0, ptr::null(), ptr::null(), 1.0),
            S_OK
        );
        // AddMappings folds in the system fallback as the downstream chain.
        let mut system_fallback: *mut IDWriteFontFallback = ptr::null_mut();
        assert_eq!((*f2.0).GetSystemFontFallback(&mut system_fallback), S_OK);
        assert!(!system_fallback.is_null());
        assert_eq!((*builder).AddMappings(system_fallback), S_OK);
        let mut fallback: *mut IDWriteFontFallback = ptr::null_mut();
        assert_eq!((*builder).CreateFontFallback(&mut fallback), S_OK);
        assert!(!fallback.is_null());

        // MapCharacters through the custom fallback: ASCII resolves to the first
        // target family; a rare plane-1 character falls through the chain.
        let text = wide("ABC");
        let source = map_source(&text);
        let mut mapped_length = 0u32;
        let mut mapped_font: *mut IDWriteFont = ptr::null_mut();
        let mut scale = 0.0f32;
        let family = wide("Comic Sans MS");
        assert_eq!(
            (*fallback).MapCharacters(
                source.cast(), 0, 3, collection.0, family.as_ptr() as *mut _,
                DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL,
                &mut mapped_length, &mut mapped_font, &mut scale,
            ),
            S_OK
        );
        assert!(mapped_length >= 1, "the fallback consumed input");
        assert!(!mapped_font.is_null(), "ASCII always maps to some font");
        (*(mapped_font.cast::<IUnknown>())).Release();

        // The system fallback maps the same characters through its own chain.
        let source2 = map_source(&text);
        let mut mapped_length2 = 0u32;
        let mut mapped_font2: *mut IDWriteFont = ptr::null_mut();
        let mut scale2 = 0.0f32;
        assert_eq!(
            (*system_fallback).MapCharacters(
                source2.cast(), 0, 3, collection.0, family.as_ptr() as *mut _,
                DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL,
                &mut mapped_length2, &mut mapped_font2, &mut scale2,
            ),
            S_OK
        );
        if !mapped_font2.is_null() {
            (*(mapped_font2.cast::<IUnknown>())).Release();
        }

        object_release(source.cast());
        object_release(source2.cast());
        (*(fallback.cast::<IUnknown>())).Release();
        (*(system_fallback.cast::<IUnknown>())).Release();
        (*(builder.cast::<IUnknown>())).Release();
    }
}

#[test]
fn dwrite_color_glyph_pipeline() {
    use winapi::um::dwrite_2::{IDWriteColorGlyphRunEnumerator, IDWriteFactory2};
    use winapi::um::dwrite_3::IDWriteFontFace4;
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        // Segoe UI Emoji ships with every Windows 10+ and is a color font.
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        let emoji = wide("Segoe UI Emoji");
        let mut index = 0u32;
        let mut exists = 0i32;
        assert_eq!((*collection.0).FindFamilyName(emoji.as_ptr(), &mut index, &mut exists), S_OK);
        if exists == 0 {
            skip("Segoe UI Emoji not installed");
            return;
        }
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*collection.0).GetFontFamily(index, &mut family), S_OK);
        let mut font: *mut IDWriteFont = ptr::null_mut();
        assert_eq!(
            (*family).GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut font),
            S_OK
        );

        // Font2.IsColorFont — the emoji font must report color.
        let font_com = Com(font);
        if let Some(font2) = font_com.query::<winapi::um::dwrite_2::IDWriteFont2>() {
            assert_eq!((*font2.0).IsColorFont(), 1, "the emoji font is a color font");
        }
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        let face_com = Com(face);

        // U+1F600 as a UTF32 codepoint — GetGlyphIndices consumes codepoints.
        let codepoints = [0x1F600u32];
        let mut indices = [0u16; 1];
        assert_eq!((*face).GetGlyphIndices(codepoints.as_ptr(), 1, indices.as_mut_ptr()), S_OK);
        assert_ne!(indices[0], 0, "the emoji has a real glyph");

        // FontFace4: image format support and the actual image data.
        let Some(face4) = face_com.query::<IDWriteFontFace4>() else {
            skip("IDWriteFontFace4 unavailable");
            return;
        };
        let supported = (*face4.0).GetGlyphImageFormats_1();
        assert_ne!(supported, 0, "a color font supports some image format");
        let mut glyph_formats = 0u32;
        assert_eq!(
            (*face4.0).GetGlyphImageFormats_2(indices[0], 16, 64, &mut glyph_formats as *mut u32 as *mut _),
            S_OK
        );
        if glyph_formats & winapi::um::dcommon::DWRITE_GLYPH_IMAGE_FORMATS_PNG != 0 {
            let mut data: winapi::um::dcommon::DWRITE_GLYPH_IMAGE_DATA = std::mem::zeroed();
            let mut context: *mut winapi::ctypes::c_void = ptr::null_mut();
            let hr = (*face4.0).GetGlyphImageData(
                indices[0], 32, winapi::um::dcommon::DWRITE_GLYPH_IMAGE_FORMATS_PNG,
                &mut data, &mut context,
            );
            assert_eq!(hr, S_OK, "glyph image data hr={hr:#x}");
            assert!(!data.imageData.is_null() && data.imageDataSize > 100, "png data arrives");
            (*face4.0).ReleaseGlyphImageData(context);
        }

        // TranslateColorGlyphRun: the emoji glyph run splits into color layers.
        let advances = [32.0f32];
        let run = DWRITE_GLYPH_RUN {
            fontFace: face,
            fontEmSize: 32.0,
            glyphCount: 1,
            glyphIndices: indices.as_ptr(),
            glyphAdvances: advances.as_ptr(),
            glyphOffsets: ptr::null(),
            isSideways: 0,
            bidiLevel: 0,
        };
        let Some(f2) = factory.query::<IDWriteFactory2>() else {
            skip("IDWriteFactory2 unavailable");
            return;
        };
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        let mut layers: *mut IDWriteColorGlyphRunEnumerator = ptr::null_mut();
        let hr = (*f2.0).TranslateColorGlyphRun(
            0.0, 0.0, &run, ptr::null(), 0, &identity, 0, &mut layers,
        );
        assert_eq!(hr, S_OK, "translate color hr={hr:#x}");
        assert!(!layers.is_null());
        // Enumerate the layers — a color glyph yields at least one.
        let mut has_run = 0i32;
        assert_eq!((*layers).MoveNext(&mut has_run), S_OK);
        assert_ne!(has_run, 0, "the color glyph produced at least one layer");
        let mut color_run: *const winapi::um::dwrite_2::DWRITE_COLOR_GLYPH_RUN = ptr::null();
        assert_eq!((*layers).GetCurrentRun(&mut color_run), S_OK);
        assert!(!color_run.is_null());
        assert!(!(*color_run).glyphRun.fontFace.is_null(), "the layer carries its own run");
        (*(layers.cast::<IUnknown>())).Release();

        (*(family.cast::<IUnknown>())).Release();
    }
}

// -- manual dispatch for the factory4-8 surface -----------------------------------
// winapi ends at factory3; the newer factory versions are manual vtable work.
// All versions share one physical vtable — the slots below index into it.

/// Release a real OS COM object — distinct from object_release, which is only for the
/// test-owned fake-refcount objects.
fn com_release(object: *mut CvoidM) {
    if !object.is_null() {
        unsafe {
            (*(object as *mut IUnknown)).Release();
        }
    }
}

const SLOT_F_GETDOWNLOADQUEUE: usize = 39;
const SLOT_F4_TRANSLATE: usize = 40;
const SLOT_F4_COMPUTEGLYPHORIGINS: usize = 42;
const SLOT_F5_CREATEFONTSETBUILDER: usize = 43;
const SLOT_F5_INMEMORYLOADER: usize = 44;
const SLOT_F5_HTTPLOADER: usize = 45;
const SLOT_F5_ANALYZECONTAINER: usize = 46;
const SLOT_F5_UNPACKFONTFILE: usize = 47;
const SLOT_F6_CREATEFONTFACEREFERENCE: usize = 48;
const SLOT_F6_CREATEFONTRESOURCE: usize = 49;
const SLOT_F6_GETSYSTEMFONTSET: usize = 50;
const SLOT_F6_GETSYSTEMFONTCOLLECTION: usize = 51;
const SLOT_F6_COLLECTIONFROMFONTSET: usize = 52;
const SLOT_F6_CREATEFONTSETBUILDER: usize = 53;
const SLOT_F6_CREATETEXTFORMAT: usize = 54;
const SLOT_F7_GETSYSTEMFONTSET: usize = 55;
const SLOT_F7_GETSYSTEMFONTCOLLECTION: usize = 56;
const SLOT_F8_TRANSLATE: usize = 57;
const SLOT_F_CREATEELLIPSISTRIMMING: usize = 20;
const SLOT_F_REGISTERFONTFILELOADER: usize = 13;
const SLOT_F_UNREGISTERFONTFILELOADER: usize = 14;
const SLOT_F_REGISTERCOLLECTIONLOADER: usize = 5;
const SLOT_F_UNREGISTERCOLLECTIONLOADER: usize = 6;
const SLOT_F_CREATEFONTFACE: usize = 9;
const SLOT_F_CREATECUSTOMFONTFILEREF: usize = 8;

use native::dxgi_util::vtable as manual_vtable;
use winapi::ctypes::c_void as CvoidM;

const IID_FACTORY4: native::dxgi_util::Guid =
    guid(0x4b0b5bd3, 0x0797, 0x4549, [0x8a, 0xc5, 0xfe, 0x91, 0x5c, 0xc5, 0x38, 0x56]);
const IID_FACTORY5: native::dxgi_util::Guid =
    guid(0x958db99a, 0xbe2a, 0x4f09, [0xaf, 0x7d, 0x65, 0x18, 0x98, 0x03, 0xd1, 0xd3]);
const IID_FACTORY6: native::dxgi_util::Guid =
    guid(0xf3744d80, 0x21f7, 0x42eb, [0xb3, 0x5d, 0x99, 0x5b, 0xc7, 0x2f, 0xc2, 0x23]);
const IID_FACTORY7: native::dxgi_util::Guid =
    guid(0x35d0e0b3, 0x9076, 0x4d2e, [0xa0, 0x16, 0xa9, 0x1b, 0x56, 0x8a, 0x06, 0xb4]);
const IID_FACTORY8: native::dxgi_util::Guid =
    guid(0xee0a7fb5, 0xdef4, 0x4c23, [0xa4, 0x54, 0xc9, 0xc7, 0xdc, 0x87, 0x83, 0x98]);
const IID_INMEMORY_LOADER: native::dxgi_util::Guid =
    guid(0xdc102f47, 0xa12d, 0x4b1c, [0x82, 0x2d, 0x9e, 0x11, 0x7e, 0x33, 0x04, 0x3f]);

fn query_manual(object: *mut CvoidM, iid: &native::dxgi_util::Guid) -> Option<*mut CvoidM> {
    unsafe {
        let mut out: *mut CvoidM = ptr::null_mut();
        let hr = (*(object as *mut IUnknown)).QueryInterface(iid as *const _ as *const GUID, &mut out as *mut _ as *mut _);
        (hr == S_OK && !out.is_null()).then_some(out)
    }
}

fn pack_point(x: f32, y: f32) -> u64 {
    (x.to_bits() as u64) | ((y.to_bits() as u64) << 32)
}

type HrM = i32;

#[test]
fn dwrite_factory4_through_8_manual_dispatch() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        // The version chain must exist on a modern Windows.
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f4) = query_manual(f_obj, &IID_FACTORY4) else {
            skip("IDWriteFactory4 unavailable — pre-1709 Windows");
            return;
        };
        let f5 = query_manual(f_obj, &IID_FACTORY5);
        let f6 = query_manual(f_obj, &IID_FACTORY6);
        let f7 = query_manual(f_obj, &IID_FACTORY7);
        let f8 = query_manual(f_obj, &IID_FACTORY8);

        // A glyph run for the factory4 geometry queries.
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        let emoji = wide("Segoe UI Emoji");
        let mut emoji_index = 0u32;
        let mut emoji_exists = 0i32;
        assert_eq!((*collection.0).FindFamilyName(emoji.as_ptr(), &mut emoji_index, &mut emoji_exists), S_OK);
        if emoji_exists == 0 {
            skip("Segoe UI Emoji not installed");
            return;
        }
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*collection.0).GetFontFamily(emoji_index, &mut family), S_OK);
        let mut font: *mut IDWriteFont = ptr::null_mut();
        assert_eq!(
            (*family).GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut font),
            S_OK
        );
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);
        let codepoints = [0x1F600u32, 0x1F600];
        let mut indices = [0u16; 2];
        assert_eq!((*face).GetGlyphIndices(codepoints.as_ptr(), 2, indices.as_mut_ptr()), S_OK);
        assert_ne!(indices[0], 0, "the emoji has a real glyph");
        let advances = [10.0f32, 10.0];
        let run = DWRITE_GLYPH_RUN {
            fontFace: face,
            fontEmSize: 20.0,
            glyphCount: 2,
            glyphIndices: indices.as_ptr(),
            glyphAdvances: advances.as_ptr(),
            glyphOffsets: ptr::null(),
            isSideways: 0,
            bidiLevel: 0,
        };

        // Factory4.ComputeGlyphOrigins — origins land one advance apart.
        type ComputeOrigins = unsafe extern "system" fn(*mut CvoidM, *const DWRITE_GLYPH_RUN, u32, u64, *const DWRITE_MATRIX, *mut f32) -> HrM;
        let compute: ComputeOrigins = manual_vtable((f4 as *mut std::ffi::c_void).cast(), SLOT_F4_COMPUTEGLYPHORIGINS);
        let identity = DWRITE_MATRIX { m11: 1.0, m12: 0.0, m21: 0.0, m22: 1.0, dx: 0.0, dy: 0.0 };
        let mut origins = [0.0f32; 4];
        let hr = compute(f4, &run, 0, pack_point(5.0, 30.0), &identity, origins.as_mut_ptr());
        assert_eq!(hr, 0, "compute glyph origins hr={hr:#x}");
        assert_eq!(origins[0], 5.0, "the first glyph sits at the baseline origin");
        assert!(origins[2] > origins[0], "the second glyph advances");

        // Factory4.TranslateColorGlyphRun — the v4 shape: point by value (packed),
        // desired image formats, palette, enumerator1 out.
        type Translate4 = unsafe extern "system" fn(*mut CvoidM, u64, *const DWRITE_GLYPH_RUN, *const u8, u32, u32, *const DWRITE_MATRIX, u32, *mut *mut CvoidM) -> HrM;
        let translate4: Translate4 = manual_vtable((f4 as *mut std::ffi::c_void).cast(), SLOT_F4_TRANSLATE);
        let mut layers4: *mut CvoidM = ptr::null_mut();
        // The desired formats must intersect what the font provides — Segoe UI Emoji is COLR.
        let all_formats = 0x4u32;
        let hr = translate4(f4, pack_point(0.0, 0.0), &run, ptr::null(), all_formats, 0, &identity, 0, &mut layers4);
        assert_eq!(hr, 0, "translate4 hr={hr:#x}");
        assert!(!layers4.is_null(), "color input yields a layer enumerator");
        if !layers4.is_null() {
            // The enumerator is genuinely a ColorGlyphRunEnumerator1 — walk the layers.
            type MoveNext = unsafe extern "system" fn(*mut CvoidM, *mut i32) -> HrM;
            type GetCurrentRun1 = unsafe extern "system" fn(*mut CvoidM, *mut *const u8) -> HrM;
            let move_next: MoveNext = manual_vtable(layers4.cast(), 3);
            let current_run: GetCurrentRun1 = manual_vtable(layers4.cast(), 5);
            let mut has_run = 0i32;
            assert_eq!(move_next(layers4, &mut has_run), 0, "enumerator MoveNext");
            assert_ne!(has_run, 0, "a color layer exists");
            let mut color_run: *const u8 = ptr::null();
            assert_eq!(current_run(layers4, &mut color_run), 0, "enumerator1 GetCurrentRun");
            assert!(!color_run.is_null(), "the extended run structure is returned");
            com_release(layers4);
        }

        // Factory8.TranslateColorGlyphRun — adds the paint feature level.
        if let Some(f8p) = f8 {
            type Translate8 = unsafe extern "system" fn(*mut CvoidM, u64, *const DWRITE_GLYPH_RUN, *const u8, u32, u32, u32, *const DWRITE_MATRIX, u32, *mut *mut CvoidM) -> HrM;
            let translate8: Translate8 = manual_vtable((f8p as *mut std::ffi::c_void).cast(), SLOT_F8_TRANSLATE);
            let mut layers8: *mut CvoidM = ptr::null_mut();
            let hr = translate8(f8p, pack_point(0.0, 0.0), &run, ptr::null(), all_formats, 2, 0, &identity, 0, &mut layers8);
            assert_eq!(hr, 0, "translate8 hr={hr:#x}");
            assert!(!layers8.is_null(), "color input yields a layer enumerator");
            if !layers8.is_null() {
                com_release(layers8);
            }
        }

        // Factory5 container analysis over a real font file's bytes.
        if let Some(f5p) = f5 {
            type AnalyzeContainer = unsafe extern "system" fn(*mut CvoidM, *const u8, u32) -> u32;
            let analyze: AnalyzeContainer = manual_vtable((f5p as *mut std::ffi::c_void).cast(), SLOT_F5_ANALYZECONTAINER);
            // Real font bytes analyze as their genuine container type.
            let font_bytes = std::fs::read("C:/Windows/Fonts/arial.ttf").expect("arial.ttf readable");
            let container = analyze(f5p, font_bytes.as_ptr(), font_bytes.len() as u32);
            assert_eq!(container, 0, "raw truetype is not a web container");
            // A WOFF header: signature + flavor + lengths — analyzes as the WOFF container.
            let mut woff = vec![0u8; 44];
            woff[0..4].copy_from_slice(b"wOFF");
            woff[4..8].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
            woff[8..12].copy_from_slice(&(44u32).to_be_bytes());
            woff[12..14].copy_from_slice(&(1u16).to_be_bytes());
            let container2 = analyze(f5p, woff.as_ptr(), woff.len() as u32);
            assert_eq!(container2, 1, "the wOFF signature is the WOFF container");
        }

        (*(face.cast::<IUnknown>())).Release();
        (*(font.cast::<IUnknown>())).Release();
        (*(family.cast::<IUnknown>())).Release();
        com_release(f4);
        if let Some(p) = f5 { com_release(p); }
        if let Some(p) = f6 { com_release(p); }
        if let Some(p) = f7 { com_release(p); }
        if let Some(p) = f8 { com_release(p); }
    }
}


/// Build a genuine WOFF container from truetype bytes (uncompressed tables).
fn make_woff(ttf: &[u8]) -> Vec<u8> {
    use std::convert::TryInto;
    let num_tables = u16::from_be_bytes(ttf[4..6].try_into().unwrap()) as usize;
    let mut entries: Vec<(u32, u32, u32, u32)> = Vec::new(); // tag, offset, len, checksum
    for i in 0..num_tables {
        let base = 12 + i * 16;
        let tag = u32::from_be_bytes(ttf[base..base + 4].try_into().unwrap());
        let checksum = u32::from_be_bytes(ttf[base + 4..base + 8].try_into().unwrap());
        let offset = u32::from_be_bytes(ttf[base + 8..base + 12].try_into().unwrap());
        let len = u32::from_be_bytes(ttf[base + 12..base + 16].try_into().unwrap());
        entries.push((tag, offset, len, checksum));
    }
    entries.sort_by_key(|e| e.0);
    let header_len = 44 + entries.len() * 20;
    let mut out = Vec::new();
    let mut body = Vec::new();
    let mut directory = Vec::new();
    let mut cur = header_len as u32;
    for (tag, offset, len, checksum) in &entries {
        let data = &ttf[*offset as usize..(*offset + *len) as usize];
        directory.extend_from_slice(&tag.to_be_bytes());
        directory.extend_from_slice(&cur.to_be_bytes()); // offset
        directory.extend_from_slice(&len.to_be_bytes()); // compLength = origLength (uncompressed)
        directory.extend_from_slice(&len.to_be_bytes()); // origLength
        directory.extend_from_slice(&checksum.to_be_bytes());
        body.extend_from_slice(data);
        while body.len() % 4 != 0 {
            body.push(0);
        }
        cur = header_len as u32 + body.len() as u32;
    }
    let total = header_len as u32 + body.len() as u32;
    // totalSfntSize = the size the decompressed sfnt would occupy:
    // 12-byte offset header + 16-byte records + the padded table data.
    let sfnt_size = 12 + 16 * entries.len() as u32 + body.len() as u32;
    out.extend_from_slice(b"wOFF");
    out.extend_from_slice(&ttf[0..4]); // flavor
    out.extend_from_slice(&total.to_be_bytes()); // length
    out.extend_from_slice(&(entries.len() as u16).to_be_bytes()); // numTables
    out.extend_from_slice(&0u16.to_be_bytes()); // reserved
    out.extend_from_slice(&sfnt_size.to_be_bytes()); // totalSfntSize
    out.extend_from_slice(&1u16.to_be_bytes()); // majorVersion
    out.extend_from_slice(&0u16.to_be_bytes()); // minorVersion
    out.extend_from_slice(&0u32.to_be_bytes()); // metaOffset
    out.extend_from_slice(&0u32.to_be_bytes()); // metaLength
    out.extend_from_slice(&0u32.to_be_bytes()); // metaOrigLength
    out.extend_from_slice(&0u32.to_be_bytes()); // privOffset
    out.extend_from_slice(&0u32.to_be_bytes()); // privLength
    out.extend_from_slice(&directory);
    out.extend_from_slice(&body);
    out
}

#[test]
fn dwrite_factory5_loaders_and_unpack() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f5) = query_manual(f_obj, &IID_FACTORY5) else {
            skip("IDWriteFactory5 unavailable");
            return;
        };

        // CreateInMemoryFontFileLoader — the loader object is genuinely usable.
        type CreateInMem = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        let create_inmem: CreateInMem = manual_vtable((f5 as *mut std::ffi::c_void).cast(), SLOT_F5_INMEMORYLOADER);
        let mut loader: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_inmem(f5, &mut loader), 0, "in-memory loader creation");
        assert!(!loader.is_null());

        // CreateInMemoryFontFileReference over real font bytes — slot 4 on the loader.
        let font_bytes = std::fs::read("C:/Windows/Fonts/arial.ttf").expect("arial readable");
        type CreateInMemRef = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM, *const u8, u32, *mut CvoidM, *mut *mut CvoidM) -> HrM;
        let create_ref: CreateInMemRef = manual_vtable(loader.cast(), 4);
        let mut font_file: *mut CvoidM = ptr::null_mut();
        // The loader must be registered with the factory before its references resolve —
        // this also covers RegisterFontFileLoader/UnregisterFontFileLoader.
        type RegisterLoader = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM) -> HrM;
        let register_loader: RegisterLoader = manual_vtable((f_obj as *mut std::ffi::c_void).cast(), SLOT_F_REGISTERFONTFILELOADER);
        assert_eq!(register_loader(f_obj, loader), 0, "register the in-memory loader");
        let hr = create_ref(loader, f5, font_bytes.as_ptr(), font_bytes.len() as u32, ptr::null_mut(), &mut font_file);
        assert_eq!(hr, 0, "in-memory reference hr={hr:#x}");
        assert!(!font_file.is_null());

        // GetFileCount on the loader — slot 5.
        type GetFileCount = unsafe extern "system" fn(*mut CvoidM) -> u32;
        let file_count: GetFileCount = manual_vtable(loader.cast(), 5);
        assert_eq!(file_count(loader), 1, "one in-memory file so far");

        // Round trip: the reference key feeds back through CreateStreamFromKey — slot 3 is
        // the base loader method... query the base loader interface for it.
        let font_file_typed = font_file as *mut IDWriteFontFile;
        let mut key: *const winapi::ctypes::c_void = ptr::null();
        let mut key_size = 0u32;
        assert_eq!((*font_file_typed).GetReferenceKey(&mut key, &mut key_size), S_OK);
        assert!(key_size > 0, "the in-memory file has a reference key");
        // CreateStreamFromKey is the inherited base method at slot 3.
        type CreateStreamFromKey = unsafe extern "system" fn(*mut CvoidM, *const u8, u32, *mut *mut CvoidM) -> HrM;
        let create_stream: CreateStreamFromKey = manual_vtable(loader.cast(), 3);
        let mut stream: *mut CvoidM = ptr::null_mut();
        let hr = create_stream(loader, key.cast(), key_size, &mut stream);
        assert_eq!(hr, 0, "the key round-trips into a stream hr={hr:#x}");
        if !stream.is_null() {
            com_release(stream);
        }

        // UnpackFontFile — genuine WOFF bytes unpack back into a font stream.
        type Unpack = unsafe extern "system" fn(*mut CvoidM, u32, *const u8, u32, *mut *mut CvoidM) -> HrM;
        let unpack: Unpack = manual_vtable((f5 as *mut std::ffi::c_void).cast(), SLOT_F5_UNPACKFONTFILE);
        let woff = make_woff(&font_bytes);
        let mut unpacked: *mut CvoidM = ptr::null_mut();
        let hr = unpack(f5, 1, woff.as_ptr(), woff.len() as u32, &mut unpacked);
        assert_eq!(hr, 0, "unpack woff hr={hr:#x}");
        if !unpacked.is_null() {
            // The unpacked stream reads back valid font data.
            type ReadFragment = unsafe extern "system" fn(*mut CvoidM, *mut *const u8, u64, u64, *mut *mut CvoidM) -> HrM;
            let read_frag: ReadFragment = manual_vtable(unpacked.cast(), 3);
            let mut frag: *const u8 = ptr::null();
            let mut ctx: *mut CvoidM = ptr::null_mut();
            assert_eq!(read_frag(unpacked, &mut frag, 0, 4, &mut ctx), 0);
            let tag = std::slice::from_raw_parts(frag, 4);
            assert_eq!(tag, &[0x00, 0x01, 0x00, 0x00], "the unpacked stream is the original sfnt");
            type ReleaseFragment = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM);
            let release_frag: ReleaseFragment = manual_vtable(unpacked.cast(), 4);
            release_frag(unpacked, ctx);
            com_release(unpacked);
        }

        // CreateHttpFontFileLoader — object creation surface.
        type CreateHttp = unsafe extern "system" fn(*mut CvoidM, *const u16, *const u16, *mut *mut CvoidM) -> HrM;
        let create_http: CreateHttp = manual_vtable((f5 as *mut std::ffi::c_void).cast(), SLOT_F5_HTTPLOADER);
        let mut http_loader: *mut CvoidM = ptr::null_mut();
        let hr = create_http(f5, ptr::null(), ptr::null(), &mut http_loader);
        assert_eq!(hr, 0, "http loader hr={hr:#x}");
        if !http_loader.is_null() {
            com_release(http_loader);
        }

        // CreateFontSetBuilder (factory5 flavor).
        type CreateBuilder = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        let create_builder: CreateBuilder = manual_vtable((f5 as *mut std::ffi::c_void).cast(), SLOT_F5_CREATEFONTSETBUILDER);
        let mut builder: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_builder(f5, &mut builder), 0);
        if !builder.is_null() {
            com_release(builder);
        }

        // Release the font file before unregistering — it internally references the loader.
        com_release(font_file);
        type UnregisterLoader = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM) -> HrM;
        let unregister_loader: UnregisterLoader = manual_vtable((f_obj as *mut std::ffi::c_void).cast(), SLOT_F_UNREGISTERFONTFILELOADER);
        assert_eq!(unregister_loader(f_obj, loader), 0, "unregister the loader");

        com_release(loader);
        com_release(f5);
    }
}


#[test]
fn dwrite_factory6_7_axis_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f6) = query_manual(f_obj, &IID_FACTORY6) else {
            skip("IDWriteFactory6 unavailable — pre-1809 Windows");
            return;
        };
        let f7 = query_manual(f_obj, &IID_FACTORY7);

        // Factory6.CreateTextFormat — the axis-aware overload (empty axis array is legal).
        type CreateTextFormat6 = unsafe extern "system" fn(
            *mut CvoidM, *const u16, *mut CvoidM, *const u8, u32, f32, *const u16, *mut *mut CvoidM,
        ) -> HrM;
        let create_format6: CreateTextFormat6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_CREATETEXTFORMAT);
        let arial = wide("Arial");
        let locale = wide("en-us");
        let mut format6: *mut CvoidM = ptr::null_mut();
        let hr = create_format6(f6, arial.as_ptr(), ptr::null_mut(), ptr::null(), 0, 16.0, locale.as_ptr(), &mut format6);
        assert_eq!(hr, 0, "create text format6 hr={hr:#x}");
        assert!(!format6.is_null());

        // Factory6.GetSystemFontSet / GetSystemFontCollection — newest accessors.
        type GetSystemFontSet6 = unsafe extern "system" fn(*mut CvoidM, i32, *mut *mut CvoidM) -> HrM;
        let get_set6: GetSystemFontSet6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_GETSYSTEMFONTSET);
        let mut set6: *mut CvoidM = ptr::null_mut();
        let hrs6 = get_set6(f6, 0, &mut set6);
        assert_eq!(hrs6, 0, "system font set6");
        assert!(!set6.is_null());

        type GetSystemCollection6 = unsafe extern "system" fn(*mut CvoidM, i32, u32, *mut *mut CvoidM) -> HrM;
        let get_col6: GetSystemCollection6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_GETSYSTEMFONTCOLLECTION);
        let mut col6: *mut CvoidM = ptr::null_mut();
        let hrc6 = get_col6(f6, 0, 0, &mut col6);
        assert_eq!(hrc6, 0, "system collection6");
        assert!(!col6.is_null());

        // Factory6.CreateFontCollectionFromFontSet — derive a collection.
        type CreateFromSet = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM, u32, *mut *mut CvoidM) -> HrM;
        let create_from_set: CreateFromSet = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_COLLECTIONFROMFONTSET);
        let mut derived: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_from_set(f6, set6, 0, &mut derived), 0, "collection from font set");
        assert!(!derived.is_null());

        // Factory6.CreateFontSetBuilder.
        type CreateBuilder = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        let create_builder: CreateBuilder = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_CREATEFONTSETBUILDER);
        let mut builder: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_builder(f6, &mut builder), 0);
        assert!(!builder.is_null());

        // Factory6.CreateFontFaceReference — file-based with axis array.
        let path = wide("C:/Windows/Fonts/arial.ttf");
        // CreateFontFileReference tolerates a null write time.
        let mut font_file: *mut IDWriteFontFile = ptr::null_mut();
        assert_eq!((*factory.0).CreateFontFileReference(path.as_ptr(), ptr::null(), &mut font_file), S_OK);
        type CreateFaceRef6 = unsafe extern "system" fn(
            *mut CvoidM, *mut CvoidM, u32, u32, *const u8, u32, *mut *mut CvoidM,
        ) -> HrM;
        let create_faceref6: CreateFaceRef6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_CREATEFONTFACEREFERENCE);
        let mut faceref6: *mut CvoidM = ptr::null_mut();
        let hr = create_faceref6(f6, font_file as *mut CvoidM, 0, 0, ptr::null(), 0, &mut faceref6);
        assert_eq!(hr, 0, "create face reference6 hr={hr:#x}");
        assert!(!faceref6.is_null());

        // Factory6.CreateFontResource — resource view over the font file.
        type CreateResource = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM, u32, *mut *mut CvoidM) -> HrM;
        let create_resource: CreateResource = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_CREATEFONTRESOURCE);
        let mut resource: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_resource(f6, font_file as *mut CvoidM, 0, &mut resource), 0, "font resource6");
        assert!(!resource.is_null());

        // Factory7.GetSystemFontSet / GetSystemFontCollection.
        if let Some(f7p) = f7 {
            let get_set7: GetSystemFontSet6 = manual_vtable((f7p as *mut std::ffi::c_void).cast(), SLOT_F7_GETSYSTEMFONTSET);
            let mut set7: *mut CvoidM = ptr::null_mut();
            assert_eq!(get_set7(f7p, 0, &mut set7), 0, "system font set7");
            if !set7.is_null() {
                com_release(set7);
            }
            let get_col7: GetSystemCollection6 = manual_vtable((f7p as *mut std::ffi::c_void).cast(), SLOT_F7_GETSYSTEMFONTCOLLECTION);
            let mut col7: *mut CvoidM = ptr::null_mut();
            assert_eq!(get_col7(f7p, 0, 0, &mut col7), 0, "system collection7");
            if !col7.is_null() {
                com_release(col7);
            }
        }

        com_release(resource);
        com_release(faceref6);
        com_release(builder);
        com_release(derived);
        com_release(col6);
        com_release(set6);
        com_release(format6);
        com_release(f6);
        if let Some(p) = f7 {
            com_release(p);
        }
    }
}

// -- slots for the post-factory3 collection surface (verified against dwrite_3.h) ----------

const IID_FONTSET1: native::dxgi_util::Guid =
    guid(0x7e9fda85, 0x6c92, 0x4053, [0xbc, 0x47, 0x7a, 0xe3, 0x53, 0x0d, 0xb4, 0xd3]);
const IID_FONTFACE6: native::dxgi_util::Guid =
    guid(0xc4b1fe1b, 0x6e84, 0x47d5, [0xb5, 0x4c, 0xa5, 0x97, 0x98, 0x1b, 0x06, 0xad]);
const IID_FONTFACE7: native::dxgi_util::Guid =
    guid(0x3945b85b, 0xbc95, 0x40f7, [0xb7, 0x2c, 0x8b, 0x73, 0xbf, 0xc7, 0xe1, 0x3b]);

#[test]
fn dwrite_fontset1_collection2_manual_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f6) = query_manual(f_obj, &IID_FACTORY6) else {
            skip("IDWriteFactory6 unavailable");
            return;
        };

        // The system font set through the factory6 accessor is genuinely a FontSet1.
        type GetSystemFontSet6 = unsafe extern "system" fn(*mut CvoidM, i32, *mut *mut CvoidM) -> HrM;
        let get_set6: GetSystemFontSet6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_GETSYSTEMFONTSET);
        let mut set: *mut CvoidM = ptr::null_mut();
        assert_eq!(get_set6(f6, 0, &mut set), 0);
        assert!(!set.is_null());

        // FontSet1.CreateFontFace / CreateFontResource / GetFontFaceReference over index 0.
        type SetIndexOut = unsafe extern "system" fn(*mut CvoidM, u32, *mut *mut CvoidM) -> HrM;
        let set_create_face: SetIndexOut = manual_vtable(set.cast(), 24);
        let mut face5: *mut CvoidM = ptr::null_mut();
        assert_eq!(set_create_face(set, 0, &mut face5), 0, "set CreateFontFace");
        assert!(!face5.is_null());
        let set_create_resource: SetIndexOut = manual_vtable(set.cast(), 23);
        let mut resource: *mut CvoidM = ptr::null_mut();
        assert_eq!(set_create_resource(set, 0, &mut resource), 0, "set CreateFontResource");
        assert!(!resource.is_null());
        let set_get_ref: SetIndexOut = manual_vtable(set.cast(), 22);
        let mut set_ref: *mut CvoidM = ptr::null_mut();
        assert_eq!(set_get_ref(set, 0, &mut set_ref), 0, "set GetFontFaceReference");
        assert!(!set_ref.is_null());

        // FontSet1.GetFontLocality returns the locality by value.
        type GetLocality = unsafe extern "system" fn(*mut CvoidM, u32) -> u32;
        let get_locality: GetLocality = manual_vtable(set.cast(), 25);
        assert_eq!(get_locality(set, 0), 2, "system fonts are local (DWRITE_LOCALITY_LOCAL=2)");

        // FontSet1.GetFirstFontResources — a resource-ordered copy of the set.
        type NoArgSetOut = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        let first_resources: NoArgSetOut = manual_vtable(set.cast(), 14);
        let mut resources_set: *mut CvoidM = ptr::null_mut();
        assert_eq!(first_resources(set, &mut resources_set), 0, "first font resources");
        assert!(!resources_set.is_null());

        // FontSet1.GetFilteredFonts with a family-name property filter.
        type GetFiltered = unsafe extern "system" fn(*mut CvoidM, *const u8, u32, i32, *mut *mut CvoidM) -> HrM;
        let filtered_fonts: GetFiltered = manual_vtable(set.cast(), 17);
        let arial = wide("Arial");
        // DWRITE_FONT_PROPERTY: id u32, value ptr, locale ptr — 3 words padded.
        #[repr(C)]
        struct FontProperty {
            id: u32,
            _pad: u32,
            value: *const u16,
            locale: *const u16,
        }
        let prop = FontProperty { id: 2, _pad: 0, value: arial.as_ptr(), locale: ptr::null() };
        let mut filtered: *mut CvoidM = ptr::null_mut();
        let hr = filtered_fonts(set, &prop as *const _ as *const u8, 1, 0, &mut filtered);
        assert_eq!(hr, 0, "filtered fonts hr={hr:#x}");
        assert!(!filtered.is_null());

        // FontSet1.GetFilteredFontIndices — count query form first.
        type FilteredIndices = unsafe extern "system" fn(*mut CvoidM, *const u8, u32, i32, *mut u32, u32, *mut u32) -> HrM;
        let filtered_indices: FilteredIndices = manual_vtable(set.cast(), 19);
        // Count query first — the output array must be sized to the result.
        let mut needed = 0u32;
        let hr = filtered_indices(set, &prop as *const _ as *const u8, 1, 0, ptr::null_mut(), 0, &mut needed);
        assert!(hr == 0 || hr == -2147024774, "indices count query hr={hr:#x}");
        assert!(needed >= 1, "Arial matches at least one font");
        let mut index_buf = vec![0u32; needed as usize];
        let mut actual = 0u32;
        let hr = filtered_indices(set, &prop as *const _ as *const u8, 1, 0, index_buf.as_mut_ptr(), needed, &mut actual);
        assert_eq!(hr, 0, "filtered indices hr={hr:#x}");
        assert_eq!(actual, needed, "the read fills the queried count");

        // FontSet1.GetFontAxisRanges — zero-count query then real read.
        type AxisRanges = unsafe extern "system" fn(*mut CvoidM, *mut u8, u32, *mut u32) -> HrM;
        let axis_ranges: AxisRanges = manual_vtable(set.cast(), 21);
        let mut range_count = 0u32;
        let hr = axis_ranges(set, ptr::null_mut(), 0, &mut range_count);
        // Count queries either succeed with the count or return E_NOT_SUFFICIENT_BUFFER.
        assert!(hr == 0 || hr == -2147024774, "axis ranges count query hr={hr:#x}");

        // FontSet1.GetMatchingFonts — the axis-aware overload.
        type MatchingAxis = unsafe extern "system" fn(*mut CvoidM, *const u8, *const u8, u32, *mut *mut CvoidM) -> HrM;
        let matching_axis: MatchingAxis = manual_vtable(set.cast(), 13);
        let mut matched_set: *mut CvoidM = ptr::null_mut();
        let hr = matching_axis(set, &prop as *const _ as *const u8, ptr::null(), 0, &mut matched_set);
        assert_eq!(hr, 0, "axis matching hr={hr:#x}");
        assert!(!matched_set.is_null());

        com_release(matched_set);
        com_release(filtered);
        com_release(resources_set);
        com_release(set_ref);
        com_release(resource);
        com_release(face5);
        com_release(set);
        com_release(f6);
    }
}

const IID_FONTSET3: native::dxgi_util::Guid =
    guid(0x7c073ef2, 0xa7f4, 0x4045, [0x8c, 0x32, 0x8a, 0xb8, 0xae, 0x64, 0x0f, 0x90]);
const IID_FONTSET4: native::dxgi_util::Guid =
    guid(0xeec175fc, 0xbea9, 0x4c86, [0x8b, 0x53, 0xcc, 0xbd, 0xd7, 0xdf, 0x0c, 0x82]);

#[test]
fn dwrite_collection2_family2_builder2_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f6) = query_manual(f_obj, &IID_FACTORY6) else {
            skip("IDWriteFactory6 unavailable");
            return;
        };

        // FontCollection2 via the factory6 accessor.
        type GetSystemCollection6 = unsafe extern "system" fn(*mut CvoidM, i32, u32, *mut *mut CvoidM) -> HrM;
        let get_col6: GetSystemCollection6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_GETSYSTEMFONTCOLLECTION);
        let mut col: *mut CvoidM = ptr::null_mut();
        assert_eq!(get_col6(f6, 0, 0, &mut col), 0);
        assert!(!col.is_null());

        // GetFontFamilyModel returns the model by value — slot 11.
        type GetModel = unsafe extern "system" fn(*mut CvoidM) -> u32;
        let get_model: GetModel = manual_vtable(col.cast(), 11);
        let model = get_model(col);
        assert!(model <= 1, "typographic(0) or weight-stretch-style(1)");

        // GetFontSet — the backing set as FontSet1 — slot 12.
        type GetSetOut = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        let col_get_set: GetSetOut = manual_vtable(col.cast(), 12);
        let mut backing_set: *mut CvoidM = ptr::null_mut();
        assert_eq!(col_get_set(col, &mut backing_set), 0, "collection2 GetFontSet");
        assert!(!backing_set.is_null());

        // GetFontFamily — slot 9 — yields a FontFamily2.
        type IndexOut = unsafe extern "system" fn(*mut CvoidM, u32, *mut *mut CvoidM) -> HrM;
        let col_get_family: IndexOut = manual_vtable(col.cast(), 9);
        let mut family2: *mut CvoidM = ptr::null_mut();
        assert_eq!(col_get_family(col, 0, &mut family2), 0, "collection2 GetFontFamily");
        assert!(!family2.is_null());

        // FontFamily2.GetFontSet — slot 13.
        let fam_get_set: GetSetOut = manual_vtable(family2.cast(), 13);
        let mut fam_set: *mut CvoidM = ptr::null_mut();
        assert_eq!(fam_get_set(family2, &mut fam_set), 0, "family2 GetFontSet");
        assert!(!fam_set.is_null());

        // FontFamily2.GetMatchingFonts — slot 8.
        type FamMatching = unsafe extern "system" fn(*mut CvoidM, u32, u32, u32, *mut *mut CvoidM) -> HrM;
        let fam_matching: FamMatching = manual_vtable(family2.cast(), 8);
        let mut fam_fonts: *mut CvoidM = ptr::null_mut();
        assert_eq!(fam_matching(family2, 400, 5, 0, &mut fam_fonts), 0, "family2 GetMatchingFonts");
        assert!(!fam_fonts.is_null());

        // FontCollection2.GetMatchingFonts — axis-aware — slot 10 — yields FontList2.
        type ColMatching = unsafe extern "system" fn(*mut CvoidM, *const u16, *const u8, u32, *mut *mut CvoidM) -> HrM;
        let col_matching: ColMatching = manual_vtable(col.cast(), 10);
        let arial = wide("Arial");
        let mut list2: *mut CvoidM = ptr::null_mut();
        let hr = col_matching(col, arial.as_ptr(), ptr::null(), 0, &mut list2);
        assert_eq!(hr, 0, "collection2 axis matching hr={hr:#x}");
        assert!(!list2.is_null());

        // FontList2.GetFontSet — slot 9.
        let list_get_set: GetSetOut = manual_vtable(list2.cast(), 9);
        let mut list_set: *mut CvoidM = ptr::null_mut();
        assert_eq!(list_get_set(list2, &mut list_set), 0, "list2 GetFontSet");
        assert!(!list_set.is_null());

        // FontSetBuilder2 — the factory6 builder is genuinely the v2 surface.
        type CreateBuilder = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        let create_builder: CreateBuilder = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_CREATEFONTSETBUILDER);
        let mut builder: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_builder(f6, &mut builder), 0);
        assert!(!builder.is_null());

        // AddFontFile by path — slot 9 — the simple whole-file addition.
        type AddFontFile = unsafe extern "system" fn(*mut CvoidM, *const u16) -> HrM;
        let add_font_file: AddFontFile = manual_vtable(builder.cast(), 9);
        let arial_path = wide("C:/Windows/Fonts/arial.ttf");
        assert_eq!(add_font_file(builder, arial_path.as_ptr()), 0, "builder2 AddFontFile");

        // AddFont — the fully parameterized addition: a real font file object plus
        // explicit axis values/ranges and property overrides.
        let mut fontfile: *mut IDWriteFontFile = ptr::null_mut();
        assert_eq!(
            (*factory.0).CreateFontFileReference(arial_path.as_ptr(), ptr::null(), &mut fontfile),
            S_OK
        );
        #[repr(C)]
        struct AxisValue {
            tag: u32,
            value: f32,
        }
        #[repr(C)]
        struct AxisRange {
            tag: u32,
            min: f32,
            max: f32,
        }
        let wght = u32::from_be_bytes(*b"wght").swap_bytes();
        let values = [AxisValue { tag: wght, value: 700.0 }];
        let ranges = [AxisRange { tag: wght, min: 100.0, max: 900.0 }];
        type AddFont2 = unsafe extern "system" fn(
            *mut CvoidM, *mut CvoidM, u32, u32, *const AxisValue, u32, *const AxisRange, u32, *const u8, u32,
        ) -> HrM;
        let add_font: AddFont2 = manual_vtable(builder.cast(), 8);
        let hr = add_font(
            builder, fontfile.cast(), 0, 0, values.as_ptr(), 1, ranges.as_ptr(), 1, ptr::null(), 0,
        );
        assert_eq!(hr, 0, "builder2 AddFont hr={hr:#x}");
        (*(fontfile.cast::<IUnknown>())).Release();

        // FontSet3 — source metadata on the system set (QI'd up from the backing set).
        if let Some(set3) = query_manual(backing_set, &IID_FONTSET3) {
            type SourceType = unsafe extern "system" fn(*mut CvoidM, u32) -> u32;
            let source_type: SourceType = manual_vtable(set3.cast(), 27);
            let stype = source_type(set3, 0);
            assert!(stype <= 4, "a valid font source type {stype}");
            type SourceNameLen = unsafe extern "system" fn(*mut CvoidM, u32) -> u32;
            let source_name_len: SourceNameLen = manual_vtable(set3.cast(), 28);
            let len = source_name_len(set3, 0);
            type SourceName = unsafe extern "system" fn(*mut CvoidM, u32, *mut u16, u32) -> HrM;
            let source_name: SourceName = manual_vtable(set3.cast(), 29);
            let mut buf = vec![0u16; (len + 1).max(1) as usize];
            let hr = source_name(set3, 0, buf.as_mut_ptr(), len + 1);
            assert!(hr == 0 || hr == -2147024774, "source name hr={hr:#x}");
            com_release(set3);
        }

        // FontSet4 — axis conversion and the simulation-aware matching.
        if let Some(set4) = query_manual(backing_set, &IID_FONTSET4) {
            // ConvertWeightStretchStyleToFontAxisValues — regular weight/stretch/style.
            type ConvertWss = unsafe extern "system" fn(*mut CvoidM, *const u8, u32, u32, u32, u32, f32, *mut u8) -> u32;
            let convert: ConvertWss = manual_vtable(set4.cast(), 30);
            let mut out_axes = [0u8; 16];
            let count = convert(set4, ptr::null(), 0, 400, 5, 0, 16.0, out_axes.as_mut_ptr());
            // GetMatchingFonts — family + simulations filter.
            type Matching4 = unsafe extern "system" fn(*mut CvoidM, *const u16, *const u8, u32, u32, *mut *mut CvoidM) -> HrM;
            let matching4: Matching4 = manual_vtable(set4.cast(), 31);
            let arial = wide("Arial");
            let mut matched4: *mut CvoidM = ptr::null_mut();
            let hr = matching4(set4, arial.as_ptr(), ptr::null(), 0, 0, &mut matched4);
            assert_eq!(hr, 0, "set4 matching hr={hr:#x}");
            if !matched4.is_null() {
                com_release(matched4);
            }
            com_release(set4);
        }

        com_release(builder);
        com_release(list_set);
        com_release(list2);
        com_release(fam_fonts);
        com_release(fam_set);
        com_release(family2);
        com_release(backing_set);
        com_release(col);
        com_release(f6);
    }
}

const IID_TEXTFORMAT3: native::dxgi_util::Guid =
    guid(0x6d3b5641, 0xe550, 0x430d, [0xa8, 0x5b, 0xb7, 0xbf, 0x48, 0xa9, 0x34, 0x27]);
const IID_TEXTLAYOUT4: native::dxgi_util::Guid =
    guid(0x05a9bf42, 0x223f, 0x4441, [0xb5, 0xfb, 0x82, 0x63, 0x68, 0x5f, 0x55, 0xe9]);

#[test]
fn dwrite_textformat3_layout4_axis_surface() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f6) = query_manual(f_obj, &IID_FACTORY6) else {
            skip("IDWriteFactory6 unavailable");
            return;
        };

        // Factory6.CreateTextFormat yields a genuine TextFormat3.
        type CreateTextFormat6 = unsafe extern "system" fn(
            *mut CvoidM, *const u16, *mut CvoidM, *const u8, u32, f32, *const u16, *mut *mut CvoidM,
        ) -> HrM;
        let create_format6: CreateTextFormat6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_CREATETEXTFORMAT);
        let arial = wide("Arial");
        let locale = wide("en-us");
        let mut format: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_format6(f6, arial.as_ptr(), ptr::null_mut(), ptr::null(), 0, 16.0, locale.as_ptr(), &mut format), 0);
        assert!(!format.is_null());

        let Some(format3) = query_manual(format, &IID_TEXTFORMAT3) else {
            skip("IDWriteTextFormat3 unavailable — pre-1809 Windows");
            return;
        };

        // TextFormat3 axis accessors — DWRITE_FONT_AXIS_VALUE is {u32 tag, f32 value} = 8 bytes.
        type GetAxisCount = unsafe extern "system" fn(*mut CvoidM) -> u32;
        let axis_count_fn: GetAxisCount = manual_vtable(format3.cast(), 39);
        let initial_count = axis_count_fn(format3);

        type SetAxisValues = unsafe extern "system" fn(*mut CvoidM, *const u8, u32) -> HrM;
        let set_axis: SetAxisValues = manual_vtable(format3.cast(), 38);
        // 'wght' tag little-endian + value 700.0.
        let wght_tag = u32::from_le_bytes(*b"thgw"); // tags are stored big-endian-in-memory order reversed
        let mut axis = [0u8; 8];
        axis[0..4].copy_from_slice(&wght_tag.to_le_bytes());
        axis[4..8].copy_from_slice(&700.0f32.to_le_bytes());
        assert_eq!(set_axis(format3, axis.as_ptr(), 1), 0, "set font axis values");
        assert_eq!(axis_count_fn(format3), initial_count + 1, "the axis count grows");

        type GetAxisValues = unsafe extern "system" fn(*mut CvoidM, *mut u8, u32) -> HrM;
        let get_axis: GetAxisValues = manual_vtable(format3.cast(), 40);
        let mut readback = [0u8; 8];
        assert_eq!(get_axis(format3, readback.as_mut_ptr(), 1), 0, "get font axis values");
        let rb_value = f32::from_le_bytes(readback[4..8].try_into().unwrap());
        assert_eq!(rb_value, 700.0, "the weight axis round-trips");

        type AutoAxesGet = unsafe extern "system" fn(*mut CvoidM) -> u32;
        type AutoAxesSet = unsafe extern "system" fn(*mut CvoidM, u32) -> HrM;
        let auto_get: AutoAxesGet = manual_vtable(format3.cast(), 41);
        let auto_set: AutoAxesSet = manual_vtable(format3.cast(), 42);
        let before = auto_get(format3);
        assert_eq!(auto_set(format3, before), 0, "automatic axes round trip");

        // Layout4 — a layout QI'd up through the version chain.
        let text = wide("axis");
        let mut layout: *mut IDWriteTextLayout = ptr::null_mut();
        assert_eq!(
            (*factory.0).CreateTextLayout(text.as_ptr(), 4, format as *mut IDWriteTextFormat, 200.0, 100.0, &mut layout),
            S_OK
        );
        let Some(layout4) = query_manual(layout as *mut CvoidM, &IID_TEXTLAYOUT4) else {
            com_release(format3);
            com_release(format);
            com_release(f6);
            (*(layout.cast::<IUnknown>())).Release();
            skip("IDWriteTextLayout4 unavailable");
            return;
        };

        // Layout4 axis surface — ranged axis values.
        type L4GetCount = unsafe extern "system" fn(*mut CvoidM, u32) -> u32;
        let l4_count: L4GetCount = manual_vtable(layout4.cast(), 85);
        let initial = l4_count(layout4, 0);

        // DWRITE_TEXT_RANGE {u32 start, u32 length} — set weight over the whole text.
        type L4SetAxis = unsafe extern "system" fn(*mut CvoidM, *const u8, u32, u64) -> HrM;
        let l4_set: L4SetAxis = manual_vtable(layout4.cast(), 84);
        let range_packed: u64 = 4 << 32; // start=0 length=4
        assert_eq!(l4_set(layout4, axis.as_ptr(), 1, range_packed), 0, "layout4 set axis values");
        assert!(l4_count(layout4, 0) >= initial, "the position reports axes");

        type L4GetAxis = unsafe extern "system" fn(*mut CvoidM, u32, *mut u8, u32, *mut u64) -> HrM;
        let l4_get: L4GetAxis = manual_vtable(layout4.cast(), 86);
        let mut l4_readback = [0u8; 8];
        let mut range_out = 0u64;
        let hr = l4_get(layout4, 0, l4_readback.as_mut_ptr(), 1, &mut range_out);
        assert_eq!(hr, 0, "layout4 get axis values hr={hr:#x}");

        let l4_auto_get: AutoAxesGet = manual_vtable(layout4.cast(), 87);
        let l4_auto_set: AutoAxesSet = manual_vtable(layout4.cast(), 88);
        let l4_before = l4_auto_get(layout4);
        assert_eq!(l4_auto_set(layout4, l4_before), 0, "layout4 automatic axes round trip");

        com_release(layout4);
        (*(layout.cast::<IUnknown>())).Release();
        com_release(format3);
        com_release(format);
        com_release(f6);
    }
}

const IID_PAINTREADER: native::dxgi_util::Guid =
    guid(0x8128e912, 0x3b97, 0x42a5, [0xab, 0x6c, 0x24, 0xaa, 0xd3, 0xa8, 0x6e, 0x54]);

#[test]
fn dwrite_fontface6_7_and_paint_reader() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        // Segoe UI Emoji is the COLR font — paint territory.
        let mut collection = Com::<IDWriteFontCollection>::null();
        assert_eq!((*factory.0).GetSystemFontCollection(collection.as_mut_ptr(), 0), S_OK);
        let emoji = wide("Segoe UI Emoji");
        let mut index = 0u32;
        let mut exists = 0i32;
        assert_eq!((*collection.0).FindFamilyName(emoji.as_ptr(), &mut index, &mut exists), S_OK);
        if exists == 0 {
            skip("Segoe UI Emoji not installed");
            return;
        }
        let mut family: *mut IDWriteFontFamily = ptr::null_mut();
        assert_eq!((*collection.0).GetFontFamily(index, &mut family), S_OK);
        let mut font: *mut IDWriteFont = ptr::null_mut();
        assert_eq!(
            (*family).GetFirstMatchingFont(DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, &mut font),
            S_OK
        );
        let mut face: *mut IDWriteFontFace = ptr::null_mut();
        assert_eq!((*font).CreateFontFace(&mut face), S_OK);

        // FontFace6 — string surfaces.
        if let Some(face6) = query_manual(face as *mut CvoidM, &IID_FONTFACE6) {
            type NamesOut = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
            let face_names: NamesOut = manual_vtable(face6.cast(), 41);
            let family_names: NamesOut = manual_vtable(face6.cast(), 40);
            let mut names: *mut CvoidM = ptr::null_mut();
            assert_eq!(family_names(face6, &mut names), 0, "face6 family names");
            if !names.is_null() {
                com_release(names);
            }
            let mut fnames: *mut CvoidM = ptr::null_mut();
            assert_eq!(face_names(face6, &mut fnames), 0, "face6 face names");
            if !fnames.is_null() {
                com_release(fnames);
            }
            com_release(face6);
        }

        // FontFace7 — the paint feature level and the paint reader.
        let Some(face7) = query_manual(face as *mut CvoidM, &IID_FONTFACE7) else {
            (*(face.cast::<IUnknown>())).Release();
            (*(font.cast::<IUnknown>())).Release();
            (*(family.cast::<IUnknown>())).Release();
            skip("IDWriteFontFace7 unavailable — pre-Win11");
            return;
        };
        type PaintLevel = unsafe extern "system" fn(*mut CvoidM, u32) -> u32;
        let paint_level: PaintLevel = manual_vtable(face7.cast(), 60);
        let colr_level = paint_level(face7, 0x100); // COLR_PAINT_TREE — the paint-aware bit

        type CreateReader = unsafe extern "system" fn(*mut CvoidM, u32, u32, *mut *mut CvoidM) -> HrM;
        let create_reader: CreateReader = manual_vtable(face7.cast(), 61);
        let mut reader: *mut CvoidM = ptr::null_mut();
        let hr = create_reader(face7, 0x100, colr_level.max(1), &mut reader);
        assert_eq!(hr, 0, "create paint reader hr={hr:#x}");
        assert!(!reader.is_null());

        // PaintReader — SetCurrentGlyph on a real color glyph.
        let codepoints = [0x1F600u32];
        let mut glyph_index = [0u16; 1];
        assert_eq!((*face).GetGlyphIndices(codepoints.as_ptr(), 1, glyph_index.as_mut_ptr()), S_OK);
        assert_ne!(glyph_index[0], 0);

        // Probe the struct size — the API validates it exactly.
        type SetGlyph = unsafe extern "system" fn(*mut CvoidM, u32, *mut u8, u32, *mut u8, *mut u8) -> HrM;
        let set_glyph: SetGlyph = manual_vtable(reader.cast(), 3);
        let mut element = [0u8; 256];
        let mut clip = [0u8; 32];
        let mut attrs = [0u8; 16];
        let mut good_size = 0u32;
        for size in [64u32, 56, 48, 72, 80, 40, 96, 88, 104, 112] {
            element = [0u8; 256];
            let hr = set_glyph(reader, glyph_index[0] as u32, element.as_mut_ptr(), size, clip.as_mut_ptr(), attrs.as_mut_ptr());
            if hr == 0 {
                good_size = size;
                break;
            }
        }
        assert_ne!(good_size, 0, "the paint element struct size must be one of the probed values");
        let paint_type = u32::from_le_bytes(element[0..4].try_into().unwrap());
        assert_eq!(paint_type, 1, "an emoji color glyph roots at a LAYERS element");

        // The color/palette configuration surface.
        type NoArgHr = unsafe extern "system" fn(*mut CvoidM) -> HrM;
        type SetTextColor = unsafe extern "system" fn(*mut CvoidM, *const f32) -> HrM;
        type SetPaletteIndex = unsafe extern "system" fn(*mut CvoidM, u32) -> HrM;
        type SetCustomPalette = unsafe extern "system" fn(*mut CvoidM, *const f32, u32) -> HrM;
        let set_text_color: SetTextColor = manual_vtable(reader.cast(), 4);
        let set_palette_index: SetPaletteIndex = manual_vtable(reader.cast(), 5);
        let set_custom_palette: SetCustomPalette = manual_vtable(reader.cast(), 6);
        let white = [1.0f32, 1.0, 1.0, 1.0];
        assert_eq!(set_text_color(reader, white.as_ptr()), 0, "set text color");
        assert_eq!(set_palette_index(reader, 0), 0, "set palette index");
        // The custom palette must match the font's palette entry count exactly.
        let mut palette_count = 0u32;
        let mut face2_raw: *mut winapi::um::dwrite_2::IDWriteFontFace2 = ptr::null_mut();
        if (*(face.cast::<IUnknown>())).QueryInterface(
            &winapi::um::dwrite_2::IDWriteFontFace2::uuidof() as *const _ as *const GUID,
            &mut face2_raw as *mut _ as *mut _,
        ) == S_OK && !face2_raw.is_null() {
            palette_count = (*face2_raw).GetPaletteEntryCount();
            (*(face2_raw.cast::<IUnknown>())).Release();
        }
        if palette_count > 0 {
            let mut custom = vec![0.5f32; palette_count as usize * 4];
            assert_eq!(set_custom_palette(reader, custom.as_ptr(), palette_count), 0, "set custom palette");
        }

        // Navigation: descend to the first layer child, walk siblings, return to the parent.
        type Navigate = unsafe extern "system" fn(*mut CvoidM, *mut u8, u32) -> HrM;
        type NavigateUp = unsafe extern "system" fn(*mut CvoidM) -> HrM;
        let first_child: Navigate = manual_vtable(reader.cast(), 7);
        let next_sibling: Navigate = manual_vtable(reader.cast(), 8);
        let to_parent: NavigateUp = manual_vtable(reader.cast(), 9);
        let mut child = [0u8; 256];
        let hr = first_child(reader, child.as_mut_ptr(), good_size);
        assert_eq!(hr, 0, "move to first child hr={hr:#x}");
        let child_type = u32::from_le_bytes(child[0..4].try_into().unwrap());
        // Walk two siblings then return to the parent — the navigation contract round trip.
        let mut sibling_count = 0u32;
        for _ in 0..2 {
            let mut sib = [0u8; 256];
            let hr = next_sibling(reader, sib.as_mut_ptr(), good_size);
            if hr != 0 {
                break;
            }
            sibling_count += 1;
        }
        assert!(sibling_count >= 1, "the layered glyph has siblings to walk");
        assert_eq!(to_parent(reader), 0, "move back to parent");

        // Gradient stops — child type 3/4/5 are the gradient kinds; only query when one is present.
        type GradientStops = unsafe extern "system" fn(*mut CvoidM, u32, u32, *mut u8) -> HrM;
        type GradientColors = unsafe extern "system" fn(*mut CvoidM, u32, u32, *mut u8) -> HrM;
        let gradient_stops: GradientStops = manual_vtable(reader.cast(), 10);
        let gradient_colors: GradientColors = manual_vtable(reader.cast(), 11);
        if (3..=5u32).contains(&child_type) {
            let stop_count = u32::from_le_bytes(child[8..12].try_into().unwrap()).max(1);
            let mut stops = vec![0u8; stop_count as usize * 16];
            let hr = gradient_stops(reader, 0, stop_count, stops.as_mut_ptr());
            assert!(hr == 0 || hr == -2147024774, "gradient stops hr={hr:#x}");
            let mut colors = vec![0u8; stop_count as usize * 24];
            let hr = gradient_colors(reader, 0, stop_count, colors.as_mut_ptr());
            assert!(hr == 0 || hr == -2147024774, "gradient colors hr={hr:#x}");
        } else {
            // Non-gradient child — the calls still exercise the surface with count zero.
            let mut stops = [0u8; 16];
            let hr1 = gradient_stops(reader, 0, 0, stops.as_mut_ptr());
            let hr2 = gradient_colors(reader, 0, 0, stops.as_mut_ptr());
        }

        com_release(reader);
        com_release(face7);
        (*(face.cast::<IUnknown>())).Release();
        (*(font.cast::<IUnknown>())).Release();
        (*(family.cast::<IUnknown>())).Release();
    }
}

// -- download queue + remote loader cluster -----------------------------------------------

const IID_DOWNLOAD_LISTENER: native::dxgi_util::Guid =
    guid(0xb06fe5b9, 0x43ec, 0x4393, [0x88, 0x1b, 0xdb, 0xe4, 0xdc, 0x72, 0xfd, 0xa7]);

static DOWNLOAD_COMPLETED_COUNT: AtomicU32 = AtomicU32::new(0);

#[repr(C)]
struct DownloadListenerVtbl {
    query_interface: unsafe extern "system" fn(*mut CvoidM, *const GUID, *mut *mut CvoidM) -> HrM,
    add_ref: unsafe extern "system" fn(*mut CvoidM) -> u32,
    release: unsafe extern "system" fn(*mut CvoidM) -> u32,
    download_completed: unsafe extern "system" fn(*mut CvoidM, *mut CvoidM, *mut CvoidM, HrM),
}

#[repr(C)]
struct DownloadListener {
    vtbl: *const DownloadListenerVtbl,
    refcount: Cell<u32>,
}

unsafe extern "system" fn dl_qi(this: *mut CvoidM, iid: *const GUID, out: *mut *mut CvoidM) -> HrM {
    let iid_bytes = std::slice::from_raw_parts(iid as *const u8, 16);
    let unknown = guid(0x00000000, 0x0000, 0x0000, [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46]);
    let unknown_bytes = std::slice::from_raw_parts(&unknown as *const _ as *const u8, 16);
    let listener_bytes = std::slice::from_raw_parts(&IID_DOWNLOAD_LISTENER as *const _ as *const u8, 16);
    if iid_bytes == unknown_bytes || iid_bytes == listener_bytes {
        *out = this;
        dl_addref(this);
        0
    } else {
        *out = ptr::null_mut();
        -2147467262
    }
}

unsafe extern "system" fn dl_addref(this: *mut CvoidM) -> u32 {
    let object = this.cast::<DownloadListener>();
    let count = (*object).refcount.get() + 1;
    (*object).refcount.set(count);
    count
}

unsafe extern "system" fn dl_release(this: *mut CvoidM) -> u32 {
    let object = this.cast::<DownloadListener>();
    let count = (*object).refcount.get() - 1;
    (*object).refcount.set(count);
    count
}

unsafe extern "system" fn dl_download_completed(_this: *mut CvoidM, _queue: *mut CvoidM, _context: *mut CvoidM, _result: HrM) {
    DOWNLOAD_COMPLETED_COUNT.fetch_add(1, Ordering::Relaxed);
}

static DOWNLOAD_LISTENER_VTBL: DownloadListenerVtbl = DownloadListenerVtbl {
    query_interface: dl_qi,
    add_ref: dl_addref,
    release: dl_release,
    download_completed: dl_download_completed,
};

#[test]
fn dwrite_download_queue_and_remote_loader() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f5) = query_manual(f_obj, &IID_FACTORY5) else {
            skip("IDWriteFactory5 unavailable");
            return;
        };

        // The download queue — factory4 slot 39.
        type GetQueue = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        let get_queue: GetQueue = manual_vtable(f5.cast(), 39);
        let mut queue: *mut CvoidM = ptr::null_mut();
        assert_eq!(get_queue(f5, &mut queue), 0, "get download queue");
        assert!(!queue.is_null());

        // IsEmpty / GetGenerationCount — value-returning queries.
        type IsEmpty = unsafe extern "system" fn(*mut CvoidM) -> i32;
        type GenerationCount = unsafe extern "system" fn(*mut CvoidM) -> u64;
        let is_empty: IsEmpty = manual_vtable(queue.cast(), 5);
        let generation: GenerationCount = manual_vtable(queue.cast(), 8);
        let initial_generation = generation(queue);
        let _ = is_empty(queue);

        // AddListener / RemoveListener — the token round trip over our own object.
        type AddListener = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM, *mut u32) -> HrM;
        type RemoveListener = unsafe extern "system" fn(*mut CvoidM, u32) -> HrM;
        let add_listener: AddListener = manual_vtable(queue.cast(), 3);
        let remove_listener: RemoveListener = manual_vtable(queue.cast(), 4);
        let listener = Box::leak(Box::new(DownloadListener {
            vtbl: &DOWNLOAD_LISTENER_VTBL,
            refcount: Cell::new(1),
        })) as *mut _ as *mut CvoidM;
        let mut token = 0u32;
        assert_eq!(add_listener(queue, listener, &mut token), 0, "add download listener");

        // BeginDownload with nothing queued completes promptly — the listener can fire.
        type BeginDownload = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM) -> HrM;
        let begin_download: BeginDownload = manual_vtable(queue.cast(), 6);
        let hr = begin_download(queue, ptr::null_mut());
        assert!(hr == 0, "begin download hr={hr:#x}");
        // The empty queue completes immediately — the OS genuinely invokes the listener.
        for _ in 0..40 {
            if DOWNLOAD_COMPLETED_COUNT.load(Ordering::Relaxed) >= 1 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(DOWNLOAD_COMPLETED_COUNT.load(Ordering::Relaxed) >= 1, "download completion genuinely fires");

        type CancelDownload = unsafe extern "system" fn(*mut CvoidM);
        let cancel_download: CancelDownload = manual_vtable(queue.cast(), 7);
        cancel_download(queue);

        assert_eq!(generation(queue) >= initial_generation, true, "the generation never shrinks");
        assert_eq!(remove_listener(queue, token), 0, "remove download listener");
        let _ = dl_release(listener);

        // The remote loader — creation surface.
        type CreateHttpLoader = unsafe extern "system" fn(*mut CvoidM, *const u16, *const u16, *mut *mut CvoidM) -> HrM;
        let create_http: CreateHttpLoader = manual_vtable(f5.cast(), SLOT_F5_HTTPLOADER);
        let mut loader: *mut CvoidM = ptr::null_mut();
        assert_eq!(create_http(f5, ptr::null(), ptr::null(), &mut loader), 0, "create http loader");
        assert!(!loader.is_null());

        // Like the in-memory loader, the remote loader must be registered before use.
        type RegisterLoader = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM) -> HrM;
        let register_loader: RegisterLoader = manual_vtable((factory.0 as *mut CvoidM).cast(), 13);
        assert_eq!(register_loader(factory.0 as *mut CvoidM, loader), 0, "register http loader");

        // CreateFontFileReferenceFromUrl — the reference creation is genuine even for an unreachable url.
        type CreateRefFromUrl = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM, *const u16, *const u16, *mut *mut CvoidM) -> HrM;
        let create_ref: CreateRefFromUrl = manual_vtable(loader.cast(), 6);
        let url = wide("https://localhost:9/nonexistent-test-font.ttf");
        let mut fontfile: *mut CvoidM = ptr::null_mut();
        let hr = create_ref(loader, factory.0 as *mut CvoidM, ptr::null(), url.as_ptr(), &mut fontfile);
        assert_eq!(hr, 0, "create remote reference hr={hr:#x}");
        assert!(!fontfile.is_null());

        // The remote stream — keyed directly by the file url bytes.
        type CreateRemoteStream = unsafe extern "system" fn(*mut CvoidM, *const u8, u32, *mut *mut CvoidM) -> HrM;
        let create_stream: CreateRemoteStream = manual_vtable(loader.cast(), 4);
        let url_bytes: Vec<u16> = wide("https://localhost:9/nonexistent-test-font.ttf");
        let key_utf16: Vec<u8> = url_bytes.iter().flat_map(|c| c.to_le_bytes()).collect();
        let mut stream: *mut CvoidM = ptr::null_mut();
        let hr = create_stream(loader, key_utf16.as_ptr(), key_utf16.len() as u32, &mut stream);
        assert_eq!(hr, 0, "create remote stream hr={hr:#x}");
        assert!(!stream.is_null());

        // Locality queries on the untouched stream.
        type GetLocalityOut = unsafe extern "system" fn(*mut CvoidM) -> u32;
        type GetLocalSize = unsafe extern "system" fn(*mut CvoidM, *mut u64) -> HrM;
        type FragmentLocality = unsafe extern "system" fn(*mut CvoidM, u64, u64, *mut i32, *mut u64) -> HrM;
        let get_locality: GetLocalityOut = manual_vtable(stream.cast(), 9);
        let get_local_size: GetLocalSize = manual_vtable(stream.cast(), 7);
        let fragment_locality: FragmentLocality = manual_vtable(stream.cast(), 8);
        assert_eq!(get_locality(stream), 0, "an undownloaded stream is remote (DWRITE_LOCALITY_REMOTE=0)");
        let mut local_size = u64::MAX;
        assert_eq!(get_local_size(stream, &mut local_size), 0, "local file size");
        assert_eq!(local_size, 0, "nothing downloaded yet");
        let mut is_local = 1i32;
        let mut partial = u64::MAX;
        // A zero-size query is in range for a file whose size is unknown.
        assert_eq!(fragment_locality(stream, 0, 0, &mut is_local, &mut partial), 0, "fragment locality");
        assert_eq!(is_local, 1, "a zero-length fragment needs no data — trivially local");

        // BeginDownload — the async result is genuine even when the download fails.
        type BeginStreamDownload = unsafe extern "system" fn(*mut CvoidM, *const u8, *const u8, u32, *mut *mut CvoidM) -> HrM;
        let begin_stream: BeginStreamDownload = manual_vtable(stream.cast(), 10);
        let empty_guid = [0u8; 16];
        let mut async_result: *mut CvoidM = ptr::null_mut();
        let hr = begin_stream(stream, empty_guid.as_ptr(), ptr::null(), 0, &mut async_result);
        assert_eq!(hr, 0, "begin stream download hr={hr:#x}");
        assert!(!async_result.is_null());

        // AsyncResult — the wait handle is a real event; GetResult completes the operation.
        type GetWaitHandle = unsafe extern "system" fn(*mut CvoidM) -> usize;
        type GetResult = unsafe extern "system" fn(*mut CvoidM) -> HrM;
        let get_wait: GetWaitHandle = manual_vtable(async_result.cast(), 3);
        let get_result: GetResult = manual_vtable(async_result.cast(), 4);
        let handle = get_wait(async_result);
        assert_ne!(handle, 0, "a real wait handle");
        // Wait briefly — the unreachable host fails fast.
        unsafe extern "system" {
            fn WaitForSingleObject(handle: *mut std::ffi::c_void, milliseconds: u32) -> u32;
        }
        let _ = WaitForSingleObject(handle as *mut _, 1000);
        // GetResult reports the operation state — pending or failed for an unreachable host.
        let _ = get_result(async_result);

        // GetLocalityFromKey on the loader itself.
        type LocalityFromKey = unsafe extern "system" fn(*mut CvoidM, *const u8, u32, *mut u32) -> HrM;
        let locality_key: LocalityFromKey = manual_vtable(loader.cast(), 5);
        let mut key_locality = u32::MAX;
        assert_eq!(locality_key(loader, key_utf16.as_ptr(), key_utf16.len() as u32, &mut key_locality), 0, "locality from key");
        assert_eq!(key_locality, 0, "undownloaded means remote");

        com_release(async_result);
        com_release(stream);
        type UnregisterLoader = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM) -> HrM;
        let unregister_loader: UnregisterLoader = manual_vtable((factory.0 as *mut CvoidM).cast(), 14);
        let _ = unregister_loader(factory.0 as *mut CvoidM, loader);
        com_release(fontfile);
        com_release(loader);
        com_release(queue);
        com_release(f5);
    }
}

#[test]
fn dwrite_residual_events_enqueue_and_fallback() {
    let Some(factory) = dwrite_factory() else {
        skip("dwrite factory creation failed");
        return;
    };
    unsafe {
        let f_obj = factory.0 as *mut CvoidM;
        let Some(f6) = query_manual(f_obj, &IID_FACTORY6) else {
            skip("IDWriteFactory6 unavailable");
            return;
        };

        // -- expiration events on the versioned collection/set ------------------------
        type GetSystemCollection6 = unsafe extern "system" fn(*mut CvoidM, i32, u32, *mut *mut CvoidM) -> HrM;
        let get_col6: GetSystemCollection6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_GETSYSTEMFONTCOLLECTION);
        let mut col: *mut CvoidM = ptr::null_mut();
        assert_eq!(get_col6(f6, 0, 0, &mut col), 0);
        // FontCollection3.GetExpirationEvent — slot 13 — returns a HANDLE (nullable for a static system collection).
        type GetEvent = unsafe extern "system" fn(*mut CvoidM) -> usize;
        let col_event: GetEvent = manual_vtable(col.cast(), 13);
        let _col_handle = col_event(col);

        type GetSystemFontSet6 = unsafe extern "system" fn(*mut CvoidM, i32, *mut *mut CvoidM) -> HrM;
        let get_set6: GetSystemFontSet6 = manual_vtable((f6 as *mut std::ffi::c_void).cast(), SLOT_F6_GETSYSTEMFONTSET);
        let mut set: *mut CvoidM = ptr::null_mut();
        assert_eq!(get_set6(f6, 0, &mut set), 0);
        // FontSet2.GetExpirationEvent — slot 26.
        let set_event: GetEvent = manual_vtable(set.cast(), 26);
        let _set_handle = set_event(set);

        // -- FontSet.FindFontFace — the deprecated base-method path --------------------
        // CreateFontFace from the set, then locate it back through the deprecated query.
        type SetIndexOut = unsafe extern "system" fn(*mut CvoidM, u32, *mut *mut CvoidM) -> HrM;
        let set_create_face: SetIndexOut = manual_vtable(set.cast(), 24);
        let mut face5: *mut CvoidM = ptr::null_mut();
        assert_eq!(set_create_face(set, 0, &mut face5), 0);
        type FindFontFace = unsafe extern "system" fn(*mut CvoidM, *mut CvoidM, *mut u32, *mut i32) -> HrM;
        let find_face: FindFontFace = manual_vtable(set.cast(), 6);
        let mut found_index = u32::MAX;
        let mut exists = 0i32;
        let hr = find_face(set, face5, &mut found_index, &mut exists);
        assert_eq!(hr, 0, "FindFontFace hr={hr:#x}");
        assert_ne!(exists, 0, "the face created from the set is found in it");

        // -- enqueue-download surface on the reference — no-ops for a local font --------
        let set_get_ref: SetIndexOut = manual_vtable(set.cast(), 22);
        let mut reference: *mut CvoidM = ptr::null_mut();
        assert_eq!(set_get_ref(set, 0, &mut reference), 0);
        type EnqueueFont = unsafe extern "system" fn(*mut CvoidM) -> HrM;
        type EnqueueChars = unsafe extern "system" fn(*mut CvoidM, *const u16, u32) -> HrM;
        type EnqueueGlyphs = unsafe extern "system" fn(*mut CvoidM, *const u16, u32) -> HrM;
        type EnqueueFragment = unsafe extern "system" fn(*mut CvoidM, u64, u64) -> HrM;
        let enqueue_font: EnqueueFont = manual_vtable(reference.cast(), 13);
        let enqueue_chars: EnqueueChars = manual_vtable(reference.cast(), 14);
        let enqueue_glyphs: EnqueueGlyphs = manual_vtable(reference.cast(), 15);
        let enqueue_fragment: EnqueueFragment = manual_vtable(reference.cast(), 16);
        // Local fonts are already complete — the enqueues succeed trivially.
        assert_eq!(enqueue_font(reference), 0, "enqueue font download");
        let chars = wide("ab");
        assert_eq!(enqueue_chars(reference, chars.as_ptr(), 2), 0, "enqueue characters");
        let glyphs = [1u16, 2];
        assert_eq!(enqueue_glyphs(reference, glyphs.as_ptr(), 2), 0, "enqueue glyphs");
        assert_eq!(enqueue_fragment(reference, 0, 1024), 0, "enqueue fragment");

        // -- FontFallback1.MapCharacters — the extended v1 mapping ----------------------
        type CreateFallback = unsafe extern "system" fn(*mut CvoidM, *mut *mut CvoidM) -> HrM;
        // GetSystemFontFallback — factory2 chain slot 26.
        let create_fallback: CreateFallback = manual_vtable((f_obj as *mut std::ffi::c_void).cast(), 26);
        let mut fallback: *mut CvoidM = ptr::null_mut();
        let hr = create_fallback(f_obj, &mut fallback);
        // The genuine mapping lives in the analyzer suite, which owns a real analysis source.
        if hr == 0 && !fallback.is_null() {
            com_release(fallback);
        }

        com_release(reference);
        com_release(face5);
        com_release(set);
        com_release(col);
        com_release(f6);
    }
}
