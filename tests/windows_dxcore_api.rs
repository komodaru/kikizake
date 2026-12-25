#![cfg(windows)]

mod native {
    pub mod dxcore;
}

use std::ffi::c_void;
use std::mem::{size_of, size_of_val, zeroed};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicU32, Ordering};

use native::dxcore::{
    DXCORE_ADAPTER_ATTRIBUTE_D3D11_GRAPHICS, DXCORE_ADAPTER_ATTRIBUTE_D3D12_GRAPHICS,
    DXCoreAdapterEngineIndex, DXCoreAdapterMemoryBudget, DXCoreAdapterMemoryBudgetNodeSegmentGroup,
    DXCoreEngineNamePropertyInput, DXCoreEngineNamePropertyOutput, DxcoreApi, IDXCoreAdapter,
    IDXCoreAdapter1, IDXCoreAdapterFactory, IDXCoreAdapterFactory1, IDXCoreAdapterList,
    IID_IDXCORE_ADAPTER, IID_IDXCORE_ADAPTER_FACTORY, IID_IDXCORE_ADAPTER_FACTORY1,
    IID_IDXCORE_ADAPTER_LIST, IID_IDXCORE_ADAPTER1, load_dxcore, query_interface, release_unknown,
};
use winapi::shared::ntdef::LUID;
use winapi::shared::winerror::S_OK;
use winapi::um::unknwnbase::IUnknown;

const ADAPTER_LIST_STALE: u32 = 0;
const ADAPTER_MEMORY_BUDGET: u32 = 1;
const HARDWARE_PREFERENCE: u32 = 0;
const GRAPHICS_WORKLOAD: u32 = 0;
const RUNTIME_FILTER_D3D11: u32 = 0x1;
const HARDWARE_TYPE_FILTER_NONE: u32 = 0;
const INSTANCE_LUID: u32 = 0;
const ADAPTER_ENGINE_COUNT: u32 = 16;
const ADAPTER_ENGINE_NAME: u32 = 17;

unsafe extern "system" fn notification_callback(
    _notification_type: u32,
    _object: *mut IUnknown,
    context: *mut c_void,
) {
    if !context.is_null() {
        unsafe { &*(context as *const AtomicU32) }.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe fn create_factory(api: &DxcoreApi) -> *mut IDXCoreAdapterFactory {
    let mut raw = null_mut();
    let hr = unsafe { (api.create_adapter_factory)(&IID_IDXCORE_ADAPTER_FACTORY, &mut raw) };
    assert_eq!(hr, S_OK, "DXCoreCreateAdapterFactory returned {hr:#010x}");
    assert!(
        !raw.is_null(),
        "DXCoreCreateAdapterFactory returned a null factory"
    );
    raw.cast()
}

unsafe fn create_adapter_list(factory: *mut IDXCoreAdapterFactory) -> *mut IDXCoreAdapterList {
    for attribute in [
        &DXCORE_ADAPTER_ATTRIBUTE_D3D11_GRAPHICS,
        &DXCORE_ADAPTER_ATTRIBUTE_D3D12_GRAPHICS,
    ] {
        let mut raw = null_mut();
        let hr = unsafe {
            (*factory).CreateAdapterList(1, attribute, &IID_IDXCORE_ADAPTER_LIST, &mut raw)
        };
        if hr == S_OK && !raw.is_null() {
            let list = raw.cast::<IDXCoreAdapterList>();
            if unsafe { (*list).GetAdapterCount() } > 0 {
                return list;
            }
        }
        if !raw.is_null() {
            unsafe { release_unknown(raw) };
        }
    }
    null_mut()
}

#[test]
fn dxcore_factory_lists_sorting_workloads_and_notifications_execute() {
    unsafe {
        let Some(api) = load_dxcore() else {
            eprintln!("skipping DXCore factory test: dxcore.dll is unavailable");
            return;
        };
        let factory = create_factory(&api);
        let list = create_adapter_list(factory);
        assert!(
            !list.is_null(),
            "no D3D11/D3D12 DXCore adapter list could be created"
        );

        let count = (*list).GetAdapterCount();
        assert!(count > 0, "DXCore adapter list is empty");
        let _stale = (*list).IsStale();

        let mut list_factory = null_mut();
        let hr = (*list).GetFactory(&IID_IDXCORE_ADAPTER_FACTORY, &mut list_factory);
        assert_eq!(
            hr, S_OK,
            "IDXCoreAdapterList::GetFactory returned {hr:#010x}"
        );
        assert!(!list_factory.is_null());
        release_unknown(list_factory);

        let preference = HARDWARE_PREFERENCE;
        let preference_supported = (*list).IsAdapterPreferenceSupported(preference);
        let sort_hr = (*list).Sort(1, &preference);
        if preference_supported {
            assert_eq!(
                sort_hr, S_OK,
                "IDXCoreAdapterList::Sort returned {sort_hr:#010x}"
            );
        }

        let notifications = AtomicU32::new(0);
        let notification_supported = (*factory).IsNotificationTypeSupported(ADAPTER_LIST_STALE);
        let mut cookie = 0u32;
        let register_hr = (*factory).RegisterEventNotification(
            list.cast::<IUnknown>(),
            ADAPTER_LIST_STALE,
            notification_callback,
            (&raw const notifications).cast_mut().cast(),
            &mut cookie,
        );
        if register_hr == S_OK && cookie != 0 {
            let unregister_hr = (*factory).UnregisterEventNotification(cookie);
            assert_eq!(
                unregister_hr, S_OK,
                "UnregisterEventNotification returned {unregister_hr:#010x}"
            );
        }
        if notification_supported {
            assert_eq!(
                register_hr, S_OK,
                "RegisterEventNotification returned {register_hr:#010x}"
            );
            assert_ne!(
                cookie, 0,
                "RegisterEventNotification returned a zero cookie"
            );
        } else {
            assert_ne!(
                register_hr, S_OK,
                "unsupported AdapterListStale registration unexpectedly succeeded"
            );
        }

        let factory1: *mut IDXCoreAdapterFactory1 =
            query_interface(factory.cast(), &IID_IDXCORE_ADAPTER_FACTORY1);
        if factory1.is_null() {
            eprintln!("IDXCoreAdapterFactory1 is unavailable on this OS");
        } else {
            let mut workload_list = null_mut();
            let workload_hr = (*factory1).CreateAdapterListByWorkload(
                GRAPHICS_WORKLOAD,
                RUNTIME_FILTER_D3D11,
                HARDWARE_TYPE_FILTER_NONE,
                &IID_IDXCORE_ADAPTER_LIST,
                &mut workload_list,
            );
            assert_eq!(
                workload_hr, S_OK,
                "CreateAdapterListByWorkload returned {workload_hr:#010x}"
            );
            assert!(!workload_list.is_null());
            release_unknown(workload_list);
            release_unknown(factory1.cast());
        }

        release_unknown(list.cast());
        release_unknown(factory.cast());
    }
}

#[test]
fn dxcore_adapter_properties_states_luid_and_input_properties_execute() {
    unsafe {
        let Some(api) = load_dxcore() else {
            eprintln!("skipping DXCore adapter test: dxcore.dll is unavailable");
            return;
        };
        let factory = create_factory(&api);
        let list = create_adapter_list(factory);
        assert!(
            !list.is_null(),
            "no D3D11/D3D12 DXCore adapter list could be created"
        );
        assert!((*list).GetAdapterCount() > 0);

        let mut adapter_raw = null_mut();
        let hr = (*list).GetAdapter(0, &IID_IDXCORE_ADAPTER, &mut adapter_raw);
        assert_eq!(
            hr, S_OK,
            "IDXCoreAdapterList::GetAdapter returned {hr:#010x}"
        );
        assert!(!adapter_raw.is_null());
        let adapter = adapter_raw.cast::<IDXCoreAdapter>();

        assert!((*adapter).IsValid(), "first DXCore adapter is invalid");
        assert!(
            (*adapter).IsAttributeSupported(&DXCORE_ADAPTER_ATTRIBUTE_D3D11_GRAPHICS)
                || (*adapter).IsAttributeSupported(&DXCORE_ADAPTER_ATTRIBUTE_D3D12_GRAPHICS),
            "adapter supports neither D3D11 nor D3D12 graphics"
        );

        let mut supported_properties = 0usize;
        for property in 0..=15u32 {
            if !(*adapter).IsPropertySupported(property) {
                continue;
            }
            supported_properties += 1;
            let mut size = 0usize;
            let size_hr = (*adapter).GetPropertySize(property, &mut size);
            assert_eq!(
                size_hr, S_OK,
                "GetPropertySize({property}) returned {size_hr:#010x}"
            );
            assert!(size > 0, "GetPropertySize({property}) returned zero");
            let mut bytes = vec![0u8; size];
            let property_hr = (*adapter).GetProperty(property, size, bytes.as_mut_ptr().cast());
            assert_eq!(
                property_hr, S_OK,
                "GetProperty({property}) returned {property_hr:#010x}"
            );
        }
        assert!(
            supported_properties >= 4,
            "only {supported_properties} ordinary DXCore adapter properties are supported"
        );

        assert!((*adapter).IsPropertySupported(INSTANCE_LUID));
        let mut luid_size = 0usize;
        assert_eq!(
            (*adapter).GetPropertySize(INSTANCE_LUID, &mut luid_size),
            S_OK
        );
        assert_eq!(luid_size, size_of::<LUID>());
        let mut luid: LUID = zeroed();
        let luid_hr = (*adapter).GetProperty(INSTANCE_LUID, luid_size, (&raw mut luid).cast());
        assert_eq!(
            luid_hr, S_OK,
            "GetProperty(InstanceLuid) returned {luid_hr:#010x}"
        );

        let mut adapter_by_luid = null_mut();
        let luid_lookup_hr =
            (*factory).GetAdapterByLuid(&luid, &IID_IDXCORE_ADAPTER, &mut adapter_by_luid);
        assert_eq!(
            luid_lookup_hr, S_OK,
            "GetAdapterByLuid returned {luid_lookup_hr:#010x}"
        );
        assert!(!adapter_by_luid.is_null());
        assert!((*(adapter_by_luid.cast::<IDXCoreAdapter>())).IsValid());
        release_unknown(adapter_by_luid);

        let mut adapter_factory = null_mut();
        let adapter_factory_hr =
            (*adapter).GetFactory(&IID_IDXCORE_ADAPTER_FACTORY, &mut adapter_factory);
        assert_eq!(
            adapter_factory_hr, S_OK,
            "IDXCoreAdapter::GetFactory returned {adapter_factory_hr:#010x}"
        );
        assert!(!adapter_factory.is_null());
        release_unknown(adapter_factory);

        let node_segment_group = DXCoreAdapterMemoryBudgetNodeSegmentGroup {
            node_index: 0,
            segment_group: 0,
        };
        let mut memory_budget: DXCoreAdapterMemoryBudget = zeroed();
        let query_supported = (*adapter).IsQueryStateSupported(ADAPTER_MEMORY_BUDGET);
        let query_hr = (*adapter).QueryState(
            ADAPTER_MEMORY_BUDGET,
            size_of_val(&node_segment_group),
            (&raw const node_segment_group).cast(),
            size_of_val(&memory_budget),
            (&raw mut memory_budget).cast(),
        );
        if query_supported {
            assert_eq!(
                query_hr, S_OK,
                "QueryState(AdapterMemoryBudget) returned {query_hr:#010x}"
            );
        } else {
            assert_ne!(
                query_hr, S_OK,
                "unsupported AdapterMemoryBudget query unexpectedly succeeded"
            );
        }

        let reservation = memory_budget.current_reservation;
        let set_supported = (*adapter).IsSetStateSupported(ADAPTER_MEMORY_BUDGET);
        let set_hr = (*adapter).SetState(
            ADAPTER_MEMORY_BUDGET,
            size_of_val(&node_segment_group),
            (&raw const node_segment_group).cast(),
            size_of_val(&reservation),
            (&raw const reservation).cast(),
        );
        if !set_supported {
            assert_ne!(
                set_hr, S_OK,
                "unsupported AdapterMemoryBudget set unexpectedly succeeded"
            );
        }

        let adapter1: *mut IDXCoreAdapter1 = query_interface(adapter.cast(), &IID_IDXCORE_ADAPTER1);
        if adapter1.is_null() {
            eprintln!("IDXCoreAdapter1 is unavailable on this OS");
        } else {
            let physical_adapter_index = 0u32;
            let mut engine_count = 0u32;
            let engine_count_hr = (*adapter1).GetPropertyWithInput(
                ADAPTER_ENGINE_COUNT,
                size_of_val(&physical_adapter_index),
                (&raw const physical_adapter_index).cast(),
                size_of_val(&engine_count),
                (&raw mut engine_count).cast(),
            );
            if (*adapter).IsPropertySupported(ADAPTER_ENGINE_COUNT) {
                assert_eq!(
                    engine_count_hr, S_OK,
                    "GetPropertyWithInput(AdapterEngineCount) returned {engine_count_hr:#010x}"
                );
            } else {
                assert_ne!(
                    engine_count_hr, S_OK,
                    "unsupported AdapterEngineCount query unexpectedly succeeded"
                );
            }

            if engine_count_hr == S_OK && engine_count > 0 {
                let mut engine_name = [0u16; 256];
                let input = DXCoreEngineNamePropertyInput {
                    adapter_engine_index: DXCoreAdapterEngineIndex {
                        physical_adapter_index: 0,
                        engine_index: 0,
                    },
                    engine_name_length: engine_name.len() as u32,
                    engine_name: engine_name.as_mut_ptr(),
                };
                let mut output: DXCoreEngineNamePropertyOutput = zeroed();
                let engine_name_hr = (*adapter1).GetPropertyWithInput(
                    ADAPTER_ENGINE_NAME,
                    size_of_val(&input),
                    (&raw const input).cast(),
                    size_of_val(&output),
                    (&raw mut output).cast(),
                );
                if (*adapter).IsPropertySupported(ADAPTER_ENGINE_NAME) {
                    assert_eq!(
                        engine_name_hr, S_OK,
                        "GetPropertyWithInput(AdapterEngineName) returned {engine_name_hr:#010x}"
                    );
                    assert!(output.engine_name_length <= engine_name.len() as u32);
                } else {
                    assert_ne!(
                        engine_name_hr, S_OK,
                        "unsupported AdapterEngineName query unexpectedly succeeded"
                    );
                }
            }
            release_unknown(adapter1.cast());
        }

        release_unknown(adapter.cast());
        release_unknown(list.cast());
        release_unknown(factory.cast());
    }
}
