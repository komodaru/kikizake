#![cfg(windows)]
#![allow(non_snake_case)]

use std::ffi::{c_char, c_void};
use std::mem::transmute;
use std::ptr::null_mut;

use winapi::shared::guiddef::GUID;
use winapi::shared::ntdef::LUID;
use winapi::shared::winerror::{HRESULT, S_OK};
use winapi::um::unknwnbase::{IUnknown, IUnknownVtbl};

type HMODULE = *mut c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> HMODULE;
    fn GetProcAddress(module: HMODULE, name: *const c_char) -> *mut c_void;
}

pub const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> GUID {
    GUID {
        Data1: data1,
        Data2: data2,
        Data3: data3,
        Data4: data4,
    }
}

pub const IID_IDXCORE_ADAPTER_FACTORY: GUID = guid(
    0x78ee5945,
    0xc36e,
    0x4b13,
    [0xa6, 0x69, 0x00, 0x5d, 0xd1, 0x1c, 0x0f, 0x06],
);
pub const IID_IDXCORE_ADAPTER_FACTORY1: GUID = guid(
    0xd5682e19,
    0x6d21,
    0x401c,
    [0x82, 0x7a, 0x9a, 0x51, 0xa4, 0xea, 0x35, 0xd7],
);
pub const IID_IDXCORE_ADAPTER_LIST: GUID = guid(
    0x526c7776,
    0x40e9,
    0x459b,
    [0xb7, 0x11, 0xf3, 0x2a, 0xd7, 0x6d, 0xfc, 0x28],
);
pub const IID_IDXCORE_ADAPTER: GUID = guid(
    0xf0db4c7f,
    0xfe5a,
    0x42a2,
    [0xbd, 0x62, 0xf2, 0xa6, 0xcf, 0x6f, 0xc8, 0x3e],
);
pub const IID_IDXCORE_ADAPTER1: GUID = guid(
    0xa0783366,
    0xcfa3,
    0x43be,
    [0x9d, 0x79, 0x55, 0xb2, 0xda, 0x97, 0xc6, 0x3c],
);

pub const DXCORE_ADAPTER_ATTRIBUTE_D3D11_GRAPHICS: GUID = guid(
    0x8c47866b,
    0x7583,
    0x450d,
    [0xf0, 0xf0, 0x6b, 0xad, 0xa8, 0x95, 0xaf, 0x4b],
);
pub const DXCORE_ADAPTER_ATTRIBUTE_D3D12_GRAPHICS: GUID = guid(
    0x0c9ece4d,
    0x2f6e,
    0x4f01,
    [0x8c, 0x96, 0xe8, 0x9e, 0x33, 0x1b, 0x47, 0xb1],
);

pub type DXCoreAdapterProperty = u32;
pub type DXCoreAdapterState = u32;
pub type DXCoreNotificationType = u32;
pub type DXCoreAdapterPreference = u32;
pub type DXCoreWorkload = u32;
pub type DXCoreRuntimeFilterFlags = u32;
pub type DXCoreHardwareTypeFilterFlags = u32;

pub type PfnDxcoreNotificationCallback =
    unsafe extern "system" fn(DXCoreNotificationType, *mut IUnknown, *mut c_void);

#[repr(C)]
pub struct DXCoreAdapterMemoryBudgetNodeSegmentGroup {
    pub node_index: u32,
    pub segment_group: u32,
}

#[repr(C)]
pub struct DXCoreAdapterMemoryBudget {
    pub budget: u64,
    pub current_usage: u64,
    pub available_for_reservation: u64,
    pub current_reservation: u64,
}

#[repr(C)]
pub struct DXCoreAdapterEngineIndex {
    pub physical_adapter_index: u32,
    pub engine_index: u32,
}

#[repr(C)]
pub struct DXCoreEngineNamePropertyInput {
    pub adapter_engine_index: DXCoreAdapterEngineIndex,
    pub engine_name_length: u32,
    pub engine_name: *mut u16,
}

#[repr(C)]
pub struct DXCoreEngineNamePropertyOutput {
    pub engine_name_length: u32,
}

#[repr(C)]
pub struct IDXCoreAdapter {
    pub lpVtbl: *const IDXCoreAdapterVtbl,
}
#[repr(C)]
pub struct IDXCoreAdapterVtbl {
    pub parent: IUnknownVtbl,
    pub IsValid: unsafe extern "system" fn(*mut IDXCoreAdapter) -> u8,
    pub IsAttributeSupported: unsafe extern "system" fn(*mut IDXCoreAdapter, *const GUID) -> u8,
    pub IsPropertySupported:
        unsafe extern "system" fn(*mut IDXCoreAdapter, DXCoreAdapterProperty) -> u8,
    pub GetProperty: unsafe extern "system" fn(
        *mut IDXCoreAdapter,
        DXCoreAdapterProperty,
        usize,
        *mut c_void,
    ) -> HRESULT,
    pub GetPropertySize: unsafe extern "system" fn(
        *mut IDXCoreAdapter,
        DXCoreAdapterProperty,
        *mut usize,
    ) -> HRESULT,
    pub IsQueryStateSupported:
        unsafe extern "system" fn(*mut IDXCoreAdapter, DXCoreAdapterState) -> u8,
    pub QueryState: unsafe extern "system" fn(
        *mut IDXCoreAdapter,
        DXCoreAdapterState,
        usize,
        *const c_void,
        usize,
        *mut c_void,
    ) -> HRESULT,
    pub IsSetStateSupported:
        unsafe extern "system" fn(*mut IDXCoreAdapter, DXCoreAdapterState) -> u8,
    pub SetState: unsafe extern "system" fn(
        *mut IDXCoreAdapter,
        DXCoreAdapterState,
        usize,
        *const c_void,
        usize,
        *const c_void,
    ) -> HRESULT,
    pub GetFactory:
        unsafe extern "system" fn(*mut IDXCoreAdapter, *const GUID, *mut *mut c_void) -> HRESULT,
}
impl IDXCoreAdapter {
    pub unsafe fn IsValid(&self) -> bool {
        unsafe { ((*self.lpVtbl).IsValid)(self as *const _ as *mut _) != 0 }
    }
    pub unsafe fn IsAttributeSupported(&self, attribute: *const GUID) -> bool {
        unsafe { ((*self.lpVtbl).IsAttributeSupported)(self as *const _ as *mut _, attribute) != 0 }
    }
    pub unsafe fn IsPropertySupported(&self, property: DXCoreAdapterProperty) -> bool {
        unsafe { ((*self.lpVtbl).IsPropertySupported)(self as *const _ as *mut _, property) != 0 }
    }
    pub unsafe fn GetProperty(
        &self,
        property: DXCoreAdapterProperty,
        buffer_size: usize,
        property_data: *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetProperty)(
                self as *const _ as *mut _,
                property,
                buffer_size,
                property_data,
            )
        }
    }
    pub unsafe fn GetPropertySize(
        &self,
        property: DXCoreAdapterProperty,
        buffer_size: *mut usize,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetPropertySize)(self as *const _ as *mut _, property, buffer_size)
        }
    }
    pub unsafe fn IsQueryStateSupported(&self, state: DXCoreAdapterState) -> bool {
        unsafe { ((*self.lpVtbl).IsQueryStateSupported)(self as *const _ as *mut _, state) != 0 }
    }
    pub unsafe fn QueryState(
        &self,
        state: DXCoreAdapterState,
        input_state_details_size: usize,
        input_state_details: *const c_void,
        output_buffer_size: usize,
        output_buffer: *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).QueryState)(
                self as *const _ as *mut _,
                state,
                input_state_details_size,
                input_state_details,
                output_buffer_size,
                output_buffer,
            )
        }
    }
    pub unsafe fn IsSetStateSupported(&self, state: DXCoreAdapterState) -> bool {
        unsafe { ((*self.lpVtbl).IsSetStateSupported)(self as *const _ as *mut _, state) != 0 }
    }
    pub unsafe fn SetState(
        &self,
        state: DXCoreAdapterState,
        input_state_details_size: usize,
        input_state_details: *const c_void,
        input_data_size: usize,
        input_data: *const c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).SetState)(
                self as *const _ as *mut _,
                state,
                input_state_details_size,
                input_state_details,
                input_data_size,
                input_data,
            )
        }
    }
    pub unsafe fn GetFactory(&self, riid: *const GUID, factory: *mut *mut c_void) -> HRESULT {
        unsafe { ((*self.lpVtbl).GetFactory)(self as *const _ as *mut _, riid, factory) }
    }
}

#[repr(C)]
pub struct IDXCoreAdapter1 {
    pub lpVtbl: *const IDXCoreAdapter1Vtbl,
}
#[repr(C)]
pub struct IDXCoreAdapter1Vtbl {
    pub parent: IDXCoreAdapterVtbl,
    pub GetPropertyWithInput: unsafe extern "system" fn(
        *mut IDXCoreAdapter1,
        DXCoreAdapterProperty,
        usize,
        *const c_void,
        usize,
        *mut c_void,
    ) -> HRESULT,
}
impl IDXCoreAdapter1 {
    pub unsafe fn GetPropertyWithInput(
        &self,
        property: DXCoreAdapterProperty,
        input_property_details_size: usize,
        input_property_details: *const c_void,
        output_buffer_size: usize,
        output_buffer: *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetPropertyWithInput)(
                self as *const _ as *mut _,
                property,
                input_property_details_size,
                input_property_details,
                output_buffer_size,
                output_buffer,
            )
        }
    }
}

#[repr(C)]
pub struct IDXCoreAdapterList {
    pub lpVtbl: *const IDXCoreAdapterListVtbl,
}
#[repr(C)]
pub struct IDXCoreAdapterListVtbl {
    pub parent: IUnknownVtbl,
    pub GetAdapter: unsafe extern "system" fn(
        *mut IDXCoreAdapterList,
        u32,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
    pub GetAdapterCount: unsafe extern "system" fn(*mut IDXCoreAdapterList) -> u32,
    pub IsStale: unsafe extern "system" fn(*mut IDXCoreAdapterList) -> u8,
    pub GetFactory: unsafe extern "system" fn(
        *mut IDXCoreAdapterList,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
    pub Sort: unsafe extern "system" fn(
        *mut IDXCoreAdapterList,
        u32,
        *const DXCoreAdapterPreference,
    ) -> HRESULT,
    pub IsAdapterPreferenceSupported:
        unsafe extern "system" fn(*mut IDXCoreAdapterList, DXCoreAdapterPreference) -> u8,
}
impl IDXCoreAdapterList {
    pub unsafe fn GetAdapter(
        &self,
        index: u32,
        riid: *const GUID,
        adapter: *mut *mut c_void,
    ) -> HRESULT {
        unsafe { ((*self.lpVtbl).GetAdapter)(self as *const _ as *mut _, index, riid, adapter) }
    }
    pub unsafe fn GetAdapterCount(&self) -> u32 {
        unsafe { ((*self.lpVtbl).GetAdapterCount)(self as *const _ as *mut _) }
    }
    pub unsafe fn IsStale(&self) -> bool {
        unsafe { ((*self.lpVtbl).IsStale)(self as *const _ as *mut _) != 0 }
    }
    pub unsafe fn GetFactory(&self, riid: *const GUID, factory: *mut *mut c_void) -> HRESULT {
        unsafe { ((*self.lpVtbl).GetFactory)(self as *const _ as *mut _, riid, factory) }
    }
    pub unsafe fn Sort(
        &self,
        num_preferences: u32,
        preferences: *const DXCoreAdapterPreference,
    ) -> HRESULT {
        unsafe { ((*self.lpVtbl).Sort)(self as *const _ as *mut _, num_preferences, preferences) }
    }
    pub unsafe fn IsAdapterPreferenceSupported(&self, preference: DXCoreAdapterPreference) -> bool {
        unsafe {
            ((*self.lpVtbl).IsAdapterPreferenceSupported)(self as *const _ as *mut _, preference)
                != 0
        }
    }
}

#[repr(C)]
pub struct IDXCoreAdapterFactory {
    pub lpVtbl: *const IDXCoreAdapterFactoryVtbl,
}
#[repr(C)]
pub struct IDXCoreAdapterFactoryVtbl {
    pub parent: IUnknownVtbl,
    pub CreateAdapterList: unsafe extern "system" fn(
        *mut IDXCoreAdapterFactory,
        u32,
        *const GUID,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
    pub GetAdapterByLuid: unsafe extern "system" fn(
        *mut IDXCoreAdapterFactory,
        *const LUID,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
    pub IsNotificationTypeSupported:
        unsafe extern "system" fn(*mut IDXCoreAdapterFactory, DXCoreNotificationType) -> u8,
    pub RegisterEventNotification: unsafe extern "system" fn(
        *mut IDXCoreAdapterFactory,
        *mut IUnknown,
        DXCoreNotificationType,
        PfnDxcoreNotificationCallback,
        *mut c_void,
        *mut u32,
    ) -> HRESULT,
    pub UnregisterEventNotification:
        unsafe extern "system" fn(*mut IDXCoreAdapterFactory, u32) -> HRESULT,
}
impl IDXCoreAdapterFactory {
    pub unsafe fn CreateAdapterList(
        &self,
        num_attributes: u32,
        filter_attributes: *const GUID,
        riid: *const GUID,
        adapter_list: *mut *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).CreateAdapterList)(
                self as *const _ as *mut _,
                num_attributes,
                filter_attributes,
                riid,
                adapter_list,
            )
        }
    }
    pub unsafe fn GetAdapterByLuid(
        &self,
        adapter_luid: *const LUID,
        riid: *const GUID,
        adapter: *mut *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetAdapterByLuid)(
                self as *const _ as *mut _,
                adapter_luid,
                riid,
                adapter,
            )
        }
    }
    pub unsafe fn IsNotificationTypeSupported(
        &self,
        notification_type: DXCoreNotificationType,
    ) -> bool {
        unsafe {
            ((*self.lpVtbl).IsNotificationTypeSupported)(
                self as *const _ as *mut _,
                notification_type,
            ) != 0
        }
    }
    pub unsafe fn RegisterEventNotification(
        &self,
        dxcore_object: *mut IUnknown,
        notification_type: DXCoreNotificationType,
        callback_function: PfnDxcoreNotificationCallback,
        callback_context: *mut c_void,
        event_cookie: *mut u32,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).RegisterEventNotification)(
                self as *const _ as *mut _,
                dxcore_object,
                notification_type,
                callback_function,
                callback_context,
                event_cookie,
            )
        }
    }
    pub unsafe fn UnregisterEventNotification(&self, event_cookie: u32) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).UnregisterEventNotification)(self as *const _ as *mut _, event_cookie)
        }
    }
}

#[repr(C)]
pub struct IDXCoreAdapterFactory1 {
    pub lpVtbl: *const IDXCoreAdapterFactory1Vtbl,
}
#[repr(C)]
pub struct IDXCoreAdapterFactory1Vtbl {
    pub parent: IDXCoreAdapterFactoryVtbl,
    pub CreateAdapterListByWorkload: unsafe extern "system" fn(
        *mut IDXCoreAdapterFactory1,
        DXCoreWorkload,
        DXCoreRuntimeFilterFlags,
        DXCoreHardwareTypeFilterFlags,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
}
impl IDXCoreAdapterFactory1 {
    pub unsafe fn CreateAdapterListByWorkload(
        &self,
        workload: DXCoreWorkload,
        runtime_filter: DXCoreRuntimeFilterFlags,
        hardware_type_filter: DXCoreHardwareTypeFilterFlags,
        riid: *const GUID,
        adapter_list: *mut *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).CreateAdapterListByWorkload)(
                self as *const _ as *mut _,
                workload,
                runtime_filter,
                hardware_type_filter,
                riid,
                adapter_list,
            )
        }
    }
}

pub type DXCoreCreateAdapterFactoryFn =
    unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT;

pub struct DxcoreApi {
    pub create_adapter_factory: DXCoreCreateAdapterFactoryFn,
}

struct Module(HMODULE);

impl Module {
    unsafe fn load(filename: &str) -> Option<Module> {
        let wide: Vec<u16> = filename.encode_utf16().chain(Some(0)).collect();
        let loaded = unsafe { LoadLibraryW(wide.as_ptr()) };
        if loaded.is_null() {
            None
        } else {
            Some(Module(loaded))
        }
    }
}

pub unsafe fn load_dxcore() -> Option<DxcoreApi> {
    let module = unsafe { Module::load("dxcore.dll") }?;
    let create = unsafe { GetProcAddress(module.0, c"DXCoreCreateAdapterFactory".as_ptr().cast()) };
    if create.is_null() {
        return None;
    }
    Some(DxcoreApi {
        create_adapter_factory: unsafe { transmute(create) },
    })
}

pub unsafe fn query_interface<T>(object: *mut c_void, riid: *const GUID) -> *mut T {
    if object.is_null() {
        return null_mut();
    }
    let unknown = object.cast::<IUnknown>();
    let mut result = null_mut();
    let hr = unsafe { (*unknown).QueryInterface(riid, &mut result) };
    if hr == S_OK {
        result.cast()
    } else {
        null_mut()
    }
}

pub unsafe fn release_unknown(object: *mut c_void) {
    if !object.is_null() {
        unsafe { (*(object.cast::<IUnknown>())).Release() };
    }
}
