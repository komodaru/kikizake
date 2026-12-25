//! Native smoke coverage for Direct3D 12 SDK configuration, device factory,
//! tools, device statistics/pageable-tools, and DRED interfaces.
//!
//! Most of these interfaces configure process-global or driver-specific tool
//! infrastructure. The test uses no-op/zero-count forms whenever available and
//! accepts ordinary HRESULT failure for interfaces that require Developer Mode,
//! a newer Agility SDK, or a driver tool contract.

#![cfg(windows)]

mod native {
    pub mod d3d12_surface;
}

use native::d3d12_surface::*;
use std::ffi::c_void;
use std::ptr;
use std::sync::Mutex;

static TEST_LOCK: Mutex<()> = Mutex::new(());

fn skip(reason: &str) {
    eprintln!("skipped: {reason}");
}

fn accepted(hr: HResult, operation: &str) {
    if hr < 0 {
        eprintln!("{operation}: HRESULT {hr:#010x}");
    }
}

type GetInterface =
    unsafe extern "system" fn(*const Guid, *const Guid, *mut *mut c_void) -> HResult;

fn global_interface(clsid: &Guid, iid: &Guid) -> Option<ComPtr> {
    let d3d12 = Module::load(b"d3d12.dll\0")?;
    let get_interface: GetInterface = d3d12.export(b"D3D12GetInterface\0")?;
    let mut object = ComPtr::null();
    // SAFETY: clsid/iid are valid input pointers and output storage is writable.
    let hr = unsafe { get_interface(clsid, iid, object.as_mut_ptr()) };
    (hr >= 0 && !object.is_null()).then_some(object)
}

fn query_borrowed(object: *mut c_void, iid: &Guid) -> Option<ComPtr> {
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
    if object.is_null() {
        return None;
    }
    // SAFETY: object is a live borrowed COM interface; QI is slot zero.
    let query: QueryInterface = unsafe { vtable(object, 0) };
    let mut result = ComPtr::null();
    // SAFETY: output storage is writable.
    let hr = unsafe { query(object, iid, result.as_mut_ptr()) };
    (hr >= 0 && !result.is_null()).then_some(result)
}

#[test]
fn d3d12_tools_and_sdk_configuration_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();

    if let Some(tools) = global_interface(&CLSID_D3D12TOOLS, &IID_ID3D12TOOLS) {
        unsafe {
            type EnableShaderInstrumentation = unsafe extern "system" fn(*mut c_void, i32);
            type ShaderInstrumentationEnabled = unsafe extern "system" fn(*mut c_void) -> i32;
            let enable: EnableShaderInstrumentation = vtable(tools.0, 3);
            enable(tools.0, 0);
            let enabled: ShaderInstrumentationEnabled = vtable(tools.0, 4);
            let _enabled = enabled(tools.0);
        }
    } else {
        skip("ID3D12Tools is unavailable");
    }

    if let Some(tools1) = global_interface(&CLSID_D3D12TOOLS, &IID_ID3D12TOOLS1) {
        unsafe {
            type EnableShaderInstrumentation = unsafe extern "system" fn(*mut c_void, i32);
            type ShaderInstrumentationEnabled = unsafe extern "system" fn(*mut c_void) -> i32;
            type ReserveGpuvaRanges = unsafe extern "system" fn(*mut c_void, *mut c_void, u32);
            type VoidThis = unsafe extern "system" fn(*mut c_void);
            let enable: EnableShaderInstrumentation = vtable(tools1.0, 3);
            enable(tools1.0, 0);
            let enabled: ShaderInstrumentationEnabled = vtable(tools1.0, 4);
            let _enabled = enabled(tools1.0);
            let reserve: ReserveGpuvaRanges = vtable(tools1.0, 5);
            reserve(tools1.0, ptr::null_mut(), 0);
            let clear: VoidThis = vtable(tools1.0, 6);
            clear(tools1.0);
        }
    }

    if let Some(tools2) = global_interface(&CLSID_D3D12TOOLS, &IID_ID3D12TOOLS2) {
        unsafe {
            type SetApplicationSpecificDriverState =
                unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HResult;
            let set_state: SetApplicationSpecificDriverState = vtable(tools2.0, 7);
            let hr = set_state(tools2.0, ptr::null_mut(), ptr::null_mut());
            accepted(hr, "ID3D12Tools2::SetApplicationSpecificDriverState");
        }
    }

    if let Some(sdk) = global_interface(&CLSID_D3D12SDKCONFIGURATION, &IID_ID3D12SDKCONFIGURATION) {
        unsafe {
            type SetSdkVersion = unsafe extern "system" fn(*mut c_void, u32, *const i8) -> HResult;
            let set_version: SetSdkVersion = vtable(sdk.0, 3);
            // Version zero with an empty path is invalid and therefore does not
            // select a different process-global SDK.
            let hr = set_version(sdk.0, 0, c"".as_ptr());
            accepted(hr, "ID3D12SDKConfiguration::SetSDKVersion");
        }
    } else {
        skip("ID3D12SDKConfiguration is unavailable");
    }

    if let Some(sdk1) = global_interface(&CLSID_D3D12SDKCONFIGURATION, &IID_ID3D12SDKCONFIGURATION1)
    {
        unsafe {
            type CreateDeviceFactory = unsafe extern "system" fn(
                *mut c_void,
                u32,
                *const i8,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            type VoidThis = unsafe extern "system" fn(*mut c_void);
            let create_factory: CreateDeviceFactory = vtable(sdk1.0, 4);
            let mut factory = ComPtr::null();
            let hr = create_factory(
                sdk1.0,
                0,
                c"".as_ptr(),
                &IID_ID3D12DEVICEFACTORY,
                factory.as_mut_ptr(),
            );
            accepted(hr, "ID3D12SDKConfiguration1::CreateDeviceFactory");
            let free_unused: VoidThis = vtable(sdk1.0, 5);
            free_unused(sdk1.0);
        }
    }
}

#[test]
fn d3d12_device_factory_and_device_configuration_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let mut factory = global_interface(&CLSID_D3D12DEVICEFACTORY, &IID_ID3D12DEVICEFACTORY);
    if factory.is_none() {
        if let Some(sdk1) =
            global_interface(&CLSID_D3D12SDKCONFIGURATION, &IID_ID3D12SDKCONFIGURATION1)
        {
            unsafe {
                type CreateDeviceFactory = unsafe extern "system" fn(
                    *mut c_void,
                    u32,
                    *const i8,
                    *const Guid,
                    *mut *mut c_void,
                ) -> HResult;
                let create_factory: CreateDeviceFactory = vtable(sdk1.0, 4);
                let mut created = ComPtr::null();
                // The system SDK version is normally registered under the
                // current major version; invalid-version failure is accepted.
                let hr = create_factory(
                    sdk1.0,
                    618,
                    c".\\".as_ptr(),
                    &IID_ID3D12DEVICEFACTORY,
                    created.as_mut_ptr(),
                );
                accepted(hr, "ID3D12SDKConfiguration1::CreateDeviceFactory(618)");
                if hr >= 0 && !created.is_null() {
                    factory = Some(created);
                }
            }
        }
    }

    if let Some(factory) = factory {
        unsafe {
            type HresultThis = unsafe extern "system" fn(*mut c_void) -> HResult;
            type VoidThis = unsafe extern "system" fn(*mut c_void);
            type SetFlags = unsafe extern "system" fn(*mut c_void, u32) -> HResult;
            type GetFlags = unsafe extern "system" fn(*mut c_void) -> u32;
            type GetConfigurationInterface = unsafe extern "system" fn(
                *mut c_void,
                *const Guid,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;
            type EnableExperimentalFeatures = unsafe extern "system" fn(
                *mut c_void,
                u32,
                *const Guid,
                *mut c_void,
                *mut u32,
            ) -> HResult;
            type CreateDevice = unsafe extern "system" fn(
                *mut c_void,
                *mut c_void,
                u32,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;

            let initialize: HresultThis = vtable(factory.0, 3);
            let hr = initialize(factory.0);
            accepted(hr, "ID3D12DeviceFactory::InitializeFromGlobalState");
            let apply: VoidThis = vtable(factory.0, 4);
            apply(factory.0);
            let get_flags: GetFlags = vtable(factory.0, 6);
            let old_flags = get_flags(factory.0);
            let set_flags: SetFlags = vtable(factory.0, 5);
            let hr = set_flags(factory.0, old_flags);
            accepted(hr, "ID3D12DeviceFactory::SetFlags");
            let _flags = get_flags(factory.0);

            let get_configuration: GetConfigurationInterface = vtable(factory.0, 7);
            let mut debug_config = ComPtr::null();
            let hr = get_configuration(
                factory.0,
                &CLSID_D3D12DEBUG,
                &IID_ID3D12DEBUG,
                debug_config.as_mut_ptr(),
            );
            accepted(hr, "ID3D12DeviceFactory::GetConfigurationInterface");

            let enable_experimental: EnableExperimentalFeatures = vtable(factory.0, 8);
            let hr =
                enable_experimental(factory.0, 0, ptr::null(), ptr::null_mut(), ptr::null_mut());
            accepted(hr, "ID3D12DeviceFactory::EnableExperimentalFeatures");

            let create_device: CreateDevice = vtable(factory.0, 9);
            let mut created_device = ComPtr::null();
            let hr = create_device(
                factory.0,
                ptr::null_mut(),
                0xb000,
                &IID_ID3D12DEVICE,
                created_device.as_mut_ptr(),
            );
            accepted(hr, "ID3D12DeviceFactory::CreateDevice");
        }
    } else {
        skip("ID3D12DeviceFactory is unavailable");
    }

    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    unsafe {
        if let Some(configuration) = query_borrowed(device.0, &IID_ID3D12DEVICECONFIGURATION) {
            type GetDesc = unsafe extern "system" fn(*mut c_void, *mut c_void) -> *mut c_void;
            type GetEnabledExperimentalFeatures =
                unsafe extern "system" fn(*mut c_void, *mut Guid, u32) -> HResult;
            type SerializeVersionedRootSignature = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                *mut *mut c_void,
                *mut *mut c_void,
            )
                -> HResult;
            type CreateDeserializer = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                usize,
                *const Guid,
                *mut *mut c_void,
            ) -> HResult;

            let get_desc: GetDesc = vtable(configuration.0, 3);
            let mut desc = [0u32; 4];
            let _returned = get_desc(configuration.0, desc.as_mut_ptr().cast());
            let enabled: GetEnabledExperimentalFeatures = vtable(configuration.0, 4);
            let hr = enabled(configuration.0, ptr::null_mut(), 0);
            accepted(
                hr,
                "ID3D12DeviceConfiguration::GetEnabledExperimentalFeatures",
            );

            let serialize: SerializeVersionedRootSignature = vtable(configuration.0, 5);
            let versioned_desc = [0u64; 16];
            let mut result = ComPtr::null();
            let mut error = ComPtr::null();
            let hr = serialize(
                configuration.0,
                versioned_desc.as_ptr().cast(),
                result.as_mut_ptr(),
                error.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12DeviceConfiguration::SerializeVersionedRootSignature",
            );

            let create_deserializer: CreateDeserializer = vtable(configuration.0, 6);
            let mut deserializer = ComPtr::null();
            let hr = create_deserializer(
                configuration.0,
                ptr::null(),
                0,
                &guid(0, 0, 0, [0; 8]),
                deserializer.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12DeviceConfiguration::CreateVersionedRootSignatureDeserializer",
            );
        }

        if let Some(configuration1) = query_borrowed(device.0, &IID_ID3D12DEVICECONFIGURATION1) {
            type CreateDeserializerFromSubobject = unsafe extern "system" fn(
                *mut c_void,
                *const c_void,
                usize,
                *const u16,
                *const Guid,
                *mut *mut c_void,
            )
                -> HResult;
            let create_subobject: CreateDeserializerFromSubobject = vtable(configuration1.0, 7);
            let name = wide("root");
            let blob = [0u8; 4];
            let mut deserializer = ComPtr::null();
            let hr = create_subobject(
                configuration1.0,
                blob.as_ptr().cast(),
                blob.len(),
                name.as_ptr(),
                &guid(0, 0, 0, [0; 8]),
                deserializer.as_mut_ptr(),
            );
            accepted(
                hr,
                "ID3D12DeviceConfiguration1::CreateVersionedRootSignatureDeserializerFromSubobjectInLibrary",
            );
        }
    }
}

#[test]
fn d3d12_device_tools_statistics_and_pageable_tools_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(device) = create_warp_device() else {
        skip("a D3D12 WARP device is unavailable");
        return;
    };
    let Some(resource) = create_buffer(device.0, 1, 0, 256) else {
        skip("a D3D12 buffer is unavailable");
        return;
    };
    let Some(heap) = create_heap(device.0, 64 * 1024) else {
        skip("a D3D12 heap is unavailable");
        return;
    };

    unsafe {
        if let Some(tools) = query_borrowed(device.0, &IID_ID3D12DEVICETOOLS) {
            type SetNextAllocationAddress = unsafe extern "system" fn(*mut c_void, u64);
            let set_next: SetNextAllocationAddress = vtable(tools.0, 3);
            set_next(tools.0, 0);
        }

        if let Some(tools1) = query_borrowed(device.0, &IID_ID3D12DEVICETOOLS1) {
            type SetNextAllocationAddress = unsafe extern "system" fn(*mut c_void, u64);
            type GetApplicationSpecificDriverState =
                unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HResult;
            type BlobStatus = unsafe extern "system" fn(*mut c_void) -> u32;
            let set_next: SetNextAllocationAddress = vtable(tools1.0, 3);
            set_next(tools1.0, 0);
            let driver_state: GetApplicationSpecificDriverState = vtable(tools1.0, 4);
            let mut blob = ComPtr::null();
            let hr = driver_state(tools1.0, blob.as_mut_ptr());
            accepted(hr, "ID3D12DeviceTools1::GetApplicationSpecificDriverState");
            let blob_status: BlobStatus = vtable(tools1.0, 5);
            let _status = blob_status(tools1.0);
        }

        if let Some(statistics) = query_borrowed(device.0, &IID_ID3D12DEVICESTATISTICS) {
            type GetStateObjectStatistics =
                unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
            let get_statistics: GetStateObjectStatistics = vtable(statistics.0, 3);
            let mut output = [0u32; 9];
            let hr = get_statistics(statistics.0, output.as_mut_ptr().cast());
            accepted(hr, "ID3D12DeviceStatistics::GetStateObjectStatistics");
        }

        for object in [resource.0, heap.0] {
            if let Some(pageable) = query_borrowed(object, &IID_ID3D12PAGEABLETOOLS) {
                type GetAllocation = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
                let get_allocation: GetAllocation = vtable(pageable.0, 3);
                let mut range = [0u64; 2];
                let hr = get_allocation(pageable.0, range.as_mut_ptr().cast());
                accepted(hr, "ID3D12PageableTools::GetAllocation");
            }
        }
    }
}

#[test]
fn d3d12_dred_settings_and_data_entrypoints() {
    let _serialized = TEST_LOCK.lock().unwrap();
    let Some(d3d12) = Module::load(b"d3d12.dll\0") else {
        skip("d3d12.dll is unavailable");
        return;
    };
    type GetDebugInterface = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
    let Some(get_debug) = d3d12.export::<GetDebugInterface>(b"D3D12GetDebugInterface\0") else {
        skip("D3D12GetDebugInterface is unavailable");
        return;
    };

    unsafe {
        for (iid, slots) in [
            (IID_ID3D12DEVICEREMOVEDEXTENDEDDATASETTINGS, 3usize..=5),
            (IID_ID3D12DEVICEREMOVEDEXTENDEDDATASETTINGS1, 3usize..=6),
            (IID_ID3D12DEVICEREMOVEDEXTENDEDDATASETTINGS2, 3usize..=7),
        ] {
            let mut settings = ComPtr::null();
            // SAFETY: output storage is writable and receives one owned reference.
            let hr = get_debug(&iid, settings.as_mut_ptr());
            accepted(hr, "D3D12GetDebugInterface(DRED settings)");
            if hr < 0 || settings.is_null() {
                continue;
            }
            for slot in slots {
                if slot == 7 {
                    type UseMarkersOnly = unsafe extern "system" fn(*mut c_void, i32);
                    let markers_only: UseMarkersOnly = vtable(settings.0, slot);
                    markers_only(settings.0, 0);
                } else {
                    type SetEnablement = unsafe extern "system" fn(*mut c_void, u32);
                    let set_enablement: SetEnablement = vtable(settings.0, slot);
                    // SYSTEM_CONTROLLED preserves the machine's default policy.
                    set_enablement(settings.0, 0);
                }
            }
        }

        let Some(device) = create_warp_device() else {
            skip("a D3D12 WARP device is unavailable");
            return;
        };
        if let Some(dred) = query_borrowed(device.0, &IID_ID3D12DEVICEREMOVEDEXTENDEDDATA) {
            type OutputCall = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
            let breadcrumbs: OutputCall = vtable(dred.0, 3);
            let mut breadcrumbs_out = [0u64; 8];
            let hr = breadcrumbs(dred.0, breadcrumbs_out.as_mut_ptr().cast());
            accepted(
                hr,
                "ID3D12DeviceRemovedExtendedData::GetAutoBreadcrumbsOutput",
            );
            let page_fault: OutputCall = vtable(dred.0, 4);
            let mut page_fault_out = [0u64; 8];
            let hr = page_fault(dred.0, page_fault_out.as_mut_ptr().cast());
            accepted(
                hr,
                "ID3D12DeviceRemovedExtendedData::GetPageFaultAllocationOutput",
            );
        }

        if let Some(dred1) = query_borrowed(device.0, &IID_ID3D12DEVICEREMOVEDEXTENDEDDATA1) {
            type OutputCall = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
            let breadcrumbs1: OutputCall = vtable(dred1.0, 5);
            let mut breadcrumbs_out = [0u64; 16];
            let hr = breadcrumbs1(dred1.0, breadcrumbs_out.as_mut_ptr().cast());
            accepted(
                hr,
                "ID3D12DeviceRemovedExtendedData1::GetAutoBreadcrumbsOutput1",
            );
            let page_fault1: OutputCall = vtable(dred1.0, 6);
            let mut page_fault_out = [0u64; 16];
            let hr = page_fault1(dred1.0, page_fault_out.as_mut_ptr().cast());
            accepted(
                hr,
                "ID3D12DeviceRemovedExtendedData1::GetPageFaultAllocationOutput1",
            );
        }

        if let Some(dred2) = query_borrowed(device.0, &IID_ID3D12DEVICEREMOVEDEXTENDEDDATA2) {
            type OutputCall = unsafe extern "system" fn(*mut c_void, *mut c_void) -> HResult;
            type GetDeviceState = unsafe extern "system" fn(*mut c_void) -> u32;
            let page_fault2: OutputCall = vtable(dred2.0, 7);
            let mut page_fault_out = [0u64; 16];
            let hr = page_fault2(dred2.0, page_fault_out.as_mut_ptr().cast());
            accepted(
                hr,
                "ID3D12DeviceRemovedExtendedData2::GetPageFaultAllocationOutput2",
            );
            let device_state: GetDeviceState = vtable(dred2.0, 8);
            let _state = device_state(dred2.0);
        }
    }
}
