#![cfg(windows)]

mod native {
    pub mod dynamic;
}

use std::ffi::c_void;
use std::mem::transmute;
use std::ptr;

use native::dynamic::Module;
use windows_sys::core::PCWSTR;
use windows_sys::Win32::Devices::DeviceQuery::{
    DevObjectTypeDeviceInterfaceClass, DevQueryFlagAllProperties, DEVPROP_FILTER_EXPRESSION,
    DEV_OBJECT, DEV_QUERY_PARAMETER, DEV_QUERY_RESULT_ACTION_DATA, HDEVQUERY,
    PDEV_QUERY_RESULT_CALLBACK,
};
use windows_sys::Win32::Devices::Properties::{DEVPROPCOMPKEY, DEVPROPERTY, DEVPROP_STORE_SYSTEM};
use windows_sys::Win32::Foundation::DEVPROPKEY;

type CloseFn = unsafe extern "system" fn(HDEVQUERY);
type CreateFn = unsafe extern "system" fn(
    i32,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    u32,
    *const DEVPROP_FILTER_EXPRESSION,
    PDEV_QUERY_RESULT_CALLBACK,
    *const c_void,
    *mut HDEVQUERY,
) -> i32;
type CreateExFn = unsafe extern "system" fn(
    i32,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    u32,
    *const DEVPROP_FILTER_EXPRESSION,
    u32,
    *const DEV_QUERY_PARAMETER,
    PDEV_QUERY_RESULT_CALLBACK,
    *const c_void,
    *mut HDEVQUERY,
) -> i32;
type CreateFromIdFn = unsafe extern "system" fn(
    i32,
    PCWSTR,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    u32,
    *const DEVPROP_FILTER_EXPRESSION,
    PDEV_QUERY_RESULT_CALLBACK,
    *const c_void,
    *mut HDEVQUERY,
) -> i32;
type CreateFromIdExFn = unsafe extern "system" fn(
    i32,
    PCWSTR,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    u32,
    *const DEVPROP_FILTER_EXPRESSION,
    u32,
    *const DEV_QUERY_PARAMETER,
    PDEV_QUERY_RESULT_CALLBACK,
    *const c_void,
    *mut HDEVQUERY,
) -> i32;
type FindPropertyFn = unsafe extern "system" fn(
    *const DEVPROPKEY,
    i32,
    PCWSTR,
    u32,
    *const DEVPROPERTY,
) -> *mut DEVPROPERTY;
type FreeObjectPropertiesFn = unsafe extern "system" fn(u32, *const DEVPROPERTY);
type FreeObjectsFn = unsafe extern "system" fn(u32, *const DEV_OBJECT);
type GetObjectPropertiesFn = unsafe extern "system" fn(
    i32,
    PCWSTR,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    *mut u32,
    *mut *mut DEVPROPERTY,
) -> i32;
type GetObjectPropertiesExFn = unsafe extern "system" fn(
    i32,
    PCWSTR,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    u32,
    *const DEV_QUERY_PARAMETER,
    *mut u32,
    *mut *mut DEVPROPERTY,
) -> i32;
type GetObjectsFn = unsafe extern "system" fn(
    i32,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    u32,
    *const DEVPROP_FILTER_EXPRESSION,
    *mut u32,
    *mut *mut DEV_OBJECT,
) -> i32;
type GetObjectsExFn = unsafe extern "system" fn(
    i32,
    u32,
    u32,
    *const DEVPROPCOMPKEY,
    u32,
    *const DEVPROP_FILTER_EXPRESSION,
    u32,
    *const DEV_QUERY_PARAMETER,
    *mut u32,
    *mut *mut DEV_OBJECT,
) -> i32;

struct DeviceQuery10 {
    close: CloseFn,
    create: CreateFn,
    create_from_id: CreateFromIdFn,
    create_from_ids: CreateFromIdFn,
    find_property: FindPropertyFn,
    free_object_properties: FreeObjectPropertiesFn,
    free_objects: FreeObjectsFn,
    get_object_properties: GetObjectPropertiesFn,
    get_objects: GetObjectsFn,
}

struct DeviceQuery11 {
    create_ex: CreateExFn,
    create_from_id_ex: CreateFromIdExFn,
    create_from_ids_ex: CreateFromIdExFn,
    get_object_properties_ex: GetObjectPropertiesExFn,
    get_objects_ex: GetObjectsExFn,
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

unsafe extern "system" fn query_callback(
    _query: HDEVQUERY,
    _context: *const c_void,
    _action: *const DEV_QUERY_RESULT_ACTION_DATA,
) {
}

fn load10() -> Option<(Module, DeviceQuery10)> {
    let module = Module::load(b"api-ms-win-devices-query-l1-1-0.dll\0")?;
    macro_rules! proc {
        ($name:literal, $ty:ty) => {
            unsafe { transmute::<*mut c_void, $ty>(module.proc(concat!($name, "\0").as_bytes())?) }
        };
    }
    let api = DeviceQuery10 {
        close: proc!("DevCloseObjectQuery", CloseFn),
        create: proc!("DevCreateObjectQuery", CreateFn),
        create_from_id: proc!("DevCreateObjectQueryFromId", CreateFromIdFn),
        create_from_ids: proc!("DevCreateObjectQueryFromIds", CreateFromIdFn),
        find_property: proc!("DevFindProperty", FindPropertyFn),
        free_object_properties: proc!("DevFreeObjectProperties", FreeObjectPropertiesFn),
        free_objects: proc!("DevFreeObjects", FreeObjectsFn),
        get_object_properties: proc!("DevGetObjectProperties", GetObjectPropertiesFn),
        get_objects: proc!("DevGetObjects", GetObjectsFn),
    };
    Some((module, api))
}

fn load11() -> Option<(Module, DeviceQuery11)> {
    let module = Module::load(b"api-ms-win-devices-query-l1-1-1.dll\0")?;
    macro_rules! proc {
        ($name:literal, $ty:ty) => {
            unsafe { transmute::<*mut c_void, $ty>(module.proc(concat!($name, "\0").as_bytes())?) }
        };
    }
    let api = DeviceQuery11 {
        create_ex: proc!("DevCreateObjectQueryEx", CreateExFn),
        create_from_id_ex: proc!("DevCreateObjectQueryFromIdEx", CreateFromIdExFn),
        create_from_ids_ex: proc!("DevCreateObjectQueryFromIdsEx", CreateFromIdExFn),
        get_object_properties_ex: proc!("DevGetObjectPropertiesEx", GetObjectPropertiesExFn),
        get_objects_ex: proc!("DevGetObjectsEx", GetObjectsExFn),
    };
    Some((module, api))
}

#[test]
fn device_query_objects_properties_and_query_lifetimes_execute() {
    let missing = wide("kikizake-no-such-device");
    let empty_ids = [0u16, 0];
    let object_type = DevObjectTypeDeviceInterfaceClass;
    let Some((_module10, base)) = load10() else {
        eprintln!("skip: api-ms-win-devices-query-l1-1-0 is unavailable");
        return;
    };

    unsafe {
        let mut object_count = 0;
        let mut objects = ptr::null_mut();
        let objects_result = (base.get_objects)(
            object_type,
            0,
            0,
            ptr::null(),
            0,
            ptr::null(),
            &raw mut object_count,
            &raw mut objects,
        );
        assert!(objects_result <= 0, "objects_result={objects_result:#x}");
        if objects_result == 0 {
            assert_eq!(objects.is_null(), object_count == 0);
            if object_count != 0 {
                let first_id = (*objects).pszObjectId;
                let mut property_count = 0;
                let mut properties = ptr::null_mut();
                let properties_result = (base.get_object_properties)(
                    object_type,
                    first_id,
                    DevQueryFlagAllProperties as u32,
                    0,
                    ptr::null(),
                    &raw mut property_count,
                    &raw mut properties,
                );
                assert!(
                    properties_result <= 0,
                    "properties_result={properties_result:#x}"
                );
                if properties_result == 0 {
                    (base.free_object_properties)(property_count, properties);
                }
            }
            (base.free_objects)(object_count, objects);
        }

        let mut query = ptr::null_mut();
        let create_result = (base.create)(
            object_type,
            0,
            0,
            ptr::null(),
            0,
            ptr::null(),
            Some(query_callback),
            ptr::null(),
            &raw mut query,
        );
        if create_result == 0 {
            assert!(!query.is_null());
            (base.close)(query);
        }

        let mut query = ptr::null_mut();
        let create_id_result = (base.create_from_id)(
            object_type,
            missing.as_ptr(),
            0,
            0,
            ptr::null(),
            0,
            ptr::null(),
            Some(query_callback),
            ptr::null(),
            &raw mut query,
        );
        if create_id_result == 0 {
            assert!(!query.is_null());
            (base.close)(query);
        }

        let mut query = ptr::null_mut();
        let create_ids_result = (base.create_from_ids)(
            object_type,
            empty_ids.as_ptr(),
            0,
            0,
            ptr::null(),
            0,
            ptr::null(),
            Some(query_callback),
            ptr::null(),
            &raw mut query,
        );
        if create_ids_result == 0 {
            assert!(!query.is_null());
            (base.close)(query);
        }

        let key = DEVPROPKEY::default();
        assert!((base.find_property)(
            &raw const key,
            DEVPROP_STORE_SYSTEM,
            ptr::null(),
            0,
            ptr::null(),
        )
        .is_null());

        if let Some((_module11, ex)) = load11() {
            let mut object_count = 0;
            let mut objects = ptr::null_mut();
            let objects_result = (ex.get_objects_ex)(
                object_type,
                0,
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                &raw mut object_count,
                &raw mut objects,
            );
            assert!(objects_result <= 0, "objects_ex_result={objects_result:#x}");
            if objects_result == 0 {
                (base.free_objects)(object_count, objects);
            }

            let mut property_count = 0;
            let mut properties = ptr::null_mut();
            let properties_result = (ex.get_object_properties_ex)(
                object_type,
                missing.as_ptr(),
                0,
                0,
                ptr::null(),
                0,
                ptr::null(),
                &raw mut property_count,
                &raw mut properties,
            );
            assert_ne!(properties_result, 0);

            let mut query = ptr::null_mut();
            let create_result = (ex.create_ex)(
                object_type,
                0,
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                Some(query_callback),
                ptr::null(),
                &raw mut query,
            );
            if create_result == 0 {
                assert!(!query.is_null());
                (base.close)(query);
            }

            let mut query = ptr::null_mut();
            let create_id_result = (ex.create_from_id_ex)(
                object_type,
                missing.as_ptr(),
                0,
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                Some(query_callback),
                ptr::null(),
                &raw mut query,
            );
            if create_id_result == 0 {
                assert!(!query.is_null());
                (base.close)(query);
            }

            let mut query = ptr::null_mut();
            let create_ids_result = (ex.create_from_ids_ex)(
                object_type,
                empty_ids.as_ptr(),
                0,
                0,
                ptr::null(),
                0,
                ptr::null(),
                0,
                ptr::null(),
                Some(query_callback),
                ptr::null(),
                &raw mut query,
            );
            if create_ids_result == 0 {
                assert!(!query.is_null());
                (base.close)(query);
            }
        } else {
            eprintln!("skip: api-ms-win-devices-query-l1-1-1 is unavailable");
        }
    }
}
