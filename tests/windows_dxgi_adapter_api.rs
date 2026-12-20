//! Native smoke coverage for DXGI factory adapter enumeration and adapter descriptions.
//!
//! DXGI is loaded dynamically. The test makes no assumptions about adapter count,
//! ordering, vendor, or hardware; systems with no adapters explicitly skip.

#![cfg(windows)]

use std::{ffi::c_void, mem::transmute, ptr};

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_IDXGI_FACTORY1: Guid = Guid {
    data1: 0x770a_ae78,
    data2: 0xf26f,
    data3: 0x4dba,
    data4: [0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87],
};

const IID_IDXGI_FACTORY2: Guid = Guid {
    data1: 0x50c8_3a1c,
    data2: 0xe072,
    data3: 0x4c48,
    data4: [0x87, 0xb0, 0x36, 0x30, 0xfa, 0x36, 0xa6, 0xd0],
};

const IID_ID3D11_DEVICE: Guid = Guid {
    data1: 0xdb6f_6ddb,
    data2: 0xac77,
    data3: 0x4e88,
    data4: [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40],
};

const DXGI_ERROR_NOT_FOUND: i32 = 0x887a_0002u32 as i32;
const DXGI_ERROR_UNSUPPORTED: i32 = 0x887a_0004u32 as i32;
const DXGI_ERROR_NOT_CURRENTLY_AVAILABLE: i32 = 0x887a_0022u32 as i32;
const E_NOINTERFACE: i32 = 0x8000_4002u32 as i32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load_dxgi() -> Option<Self> {
        const DXGI_DLL: [u16; 9] = [
            b'd' as u16,
            b'x' as u16,
            b'g' as u16,
            b'i' as u16,
            b'.' as u16,
            b'd' as u16,
            b'l' as u16,
            b'l' as u16,
            0,
        ];
        let module = unsafe { LoadLibraryW(DXGI_DLL.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}

struct ComPtr(*mut c_void);

impl ComPtr {
    fn new() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

#[repr(C)]
struct AdapterLuid {
    low_part: u32,
    high_part: i32,
}

/// ABI layout of DXGI_ADAPTER_DESC (without the DXGI_ADAPTER_DESC1 flags field).
#[repr(C)]
struct AdapterDesc {
    description: [u16; 128],
    vendor_id: u32,
    device_id: u32,
    sub_sys_id: u32,
    revision: u32,
    dedicated_video_memory: usize,
    dedicated_system_memory: usize,
    shared_system_memory: usize,
    adapter_luid: AdapterLuid,
}

/// ABI layout of DXGI_ADAPTER_DESC1 (SIZE_T fields are pointer-sized).
#[repr(C)]
struct AdapterDesc1 {
    description: [u16; 128],
    vendor_id: u32,
    device_id: u32,
    sub_sys_id: u32,
    revision: u32,
    dedicated_video_memory: usize,
    dedicated_system_memory: usize,
    shared_system_memory: usize,
    adapter_luid: AdapterLuid,
    flags: u32,
}

/// LARGE_INTEGER's SDK ABI is a signed 64-bit integer.
#[repr(C)]
struct LargeInteger {
    quad_part: i64,
}

#[test]
fn dxgi_factory1_enumerates_adapters_with_valid_desc1() {
    let Some(dxgi) = Module::load_dxgi() else {
        eprintln!("skipped: dxgi.dll is unavailable");
        return;
    };
    let Some(create_factory) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("skipped: CreateDXGIFactory1 entrypoint is unavailable");
        return;
    };

    type CreateFactory1 = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> i32;
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type EnumAdapters = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    type GetWindowAssociation = unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32;
    type EnumAdapters1 = unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32;
    type GetDesc1 = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc1) -> i32;
    type IsCurrent = unsafe extern "system" fn(*mut c_void) -> i32;
    type GetParent = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type GetDesc = unsafe extern "system" fn(*mut c_void, *mut AdapterDesc) -> i32;
    type CheckInterfaceSupport =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut LargeInteger) -> i32;
    type IsWindowedStereoEnabled = unsafe extern "system" fn(*mut c_void) -> i32;

    let create_factory: CreateFactory1 = unsafe { transmute(create_factory) };
    let mut factory = ComPtr::new();
    let hr = unsafe { create_factory(&IID_IDXGI_FACTORY1, factory.as_mut_ptr()) };
    assert_eq!(hr, 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(
        !factory.0.is_null(),
        "CreateDXGIFactory1 succeeded with a null factory"
    );

    // dxgi.h places IDXGIFactory::EnumAdapters at slot 7, after the seven
    // IDXGIObject slots. IDXGIFactory1 adds EnumAdapters1 and IsCurrent at 12/13.
    let factory_vtable = unsafe { *(factory.0 as *mut *const *const c_void) };
    let query_interface: QueryInterface = unsafe { transmute(*factory_vtable) };
    let enum_adapters: EnumAdapters = unsafe { transmute(*factory_vtable.add(7)) };
    // dxgi.h puts GetWindowAssociation after EnumAdapters and
    // MakeWindowAssociation, at absolute vtable slot 9.
    let get_window_association: GetWindowAssociation = unsafe { transmute(*factory_vtable.add(9)) };
    let enum_adapters1: EnumAdapters1 = unsafe { transmute(*factory_vtable.add(12)) };
    let is_current: IsCurrent = unsafe { transmute(*factory_vtable.add(13)) };
    assert_ne!(
        unsafe { is_current(factory.0) },
        0,
        "newly created IDXGIFactory1::IsCurrent reported FALSE"
    );

    // No window association has been set on this new factory. The output
    // pointer is initialized non-null so success must overwrite it with NULL.
    let mut associated_window = factory.0;
    let hr = unsafe { get_window_association(factory.0, &mut associated_window) };
    match hr {
        0 => assert!(
            associated_window.is_null(),
            "unassociated factory returned a non-null HWND"
        ),
        DXGI_ERROR_NOT_CURRENTLY_AVAILABLE => {
            eprintln!("skipped: GetWindowAssociation is unavailable in Session 0");
        }
        _ => panic!("IDXGIFactory::GetWindowAssociation failed: HRESULT {hr:#010x}"),
    }

    {
        let mut factory2 = ComPtr::new();
        let hr = unsafe { query_interface(factory.0, &IID_IDXGI_FACTORY2, factory2.as_mut_ptr()) };
        if hr == E_NOINTERFACE {
            eprintln!("skipped: IDXGIFactory2 is not supported by this DXGI runtime");
        } else {
            assert_eq!(
                hr, 0,
                "QueryInterface(IDXGIFactory2) failed: HRESULT {hr:#010x}"
            );
            assert!(
                !factory2.0.is_null(),
                "QueryInterface(IDXGIFactory2) succeeded with a null interface"
            );

            // dxgi1_2.h places IsWindowedStereoEnabled after IDXGIFactory1's
            // 14 slots, at slot 14, with BOOL (This) signature.
            let factory2_vtable = unsafe { *(factory2.0 as *mut *const *const c_void) };
            let is_windowed_stereo_enabled: IsWindowedStereoEnabled =
                unsafe { transmute(*factory2_vtable.add(14)) };
            let stereo_enabled = unsafe { is_windowed_stereo_enabled(factory2.0) };
            assert!(
                stereo_enabled == 0 || stereo_enabled == 1,
                "IsWindowedStereoEnabled returned non-BOOL value {stereo_enabled}"
            );
        }
    }

    {
        let mut adapter = ComPtr::new();
        let hr = unsafe { enum_adapters(factory.0, 0, adapter.as_mut_ptr()) };
        if hr == 0 {
            assert!(
                !adapter.0.is_null(),
                "IDXGIFactory::EnumAdapters(0) succeeded with a null adapter"
            );
        } else {
            assert_eq!(
                hr, DXGI_ERROR_NOT_FOUND,
                "IDXGIFactory::EnumAdapters(0) failed: HRESULT {hr:#010x}"
            );
        }
    }

    let mut index = 0u32;
    loop {
        let mut adapter = ComPtr::new();
        let hr = unsafe { enum_adapters1(factory.0, index, adapter.as_mut_ptr()) };
        if hr == DXGI_ERROR_NOT_FOUND {
            if index == 0 {
                eprintln!("skipped: DXGI reports no adapters");
                return;
            }
            break;
        }
        assert_eq!(
            hr, 0,
            "IDXGIFactory1::EnumAdapters1({index}) failed: HRESULT {hr:#010x}"
        );
        assert!(
            !adapter.0.is_null(),
            "EnumAdapters1({index}) succeeded with a null adapter"
        );

        if index == 0 {
            // IDXGIObject::GetParent is inherited by IDXGIAdapter1 at slot 6.
            // dxgi.h declares HRESULT GetParent(This, REFIID, void**).
            let adapter_vtable = unsafe { *(adapter.0 as *mut *const *const c_void) };
            let get_parent: GetParent = unsafe { transmute(*adapter_vtable.add(6)) };
            let mut parent = ComPtr::new();
            let hr = unsafe { get_parent(adapter.0, &IID_IDXGI_FACTORY1, parent.as_mut_ptr()) };
            assert_eq!(
                hr, 0,
                "IDXGIObject::GetParent(IDXGIFactory1) failed: HRESULT {hr:#010x}"
            );
            assert!(
                !parent.0.is_null(),
                "IDXGIObject::GetParent succeeded with a null parent"
            );

            // dxgi.h's IDXGIAdapterVtbl has GetDesc at slot 8 and
            // CheckInterfaceSupport at slot 9 (after seven IDXGIObject slots
            // and EnumOutputs at slot 7).
            let get_desc: GetDesc = unsafe { transmute(*adapter_vtable.add(8)) };
            let mut legacy_desc = AdapterDesc {
                description: [0; 128],
                vendor_id: 0,
                device_id: 0,
                sub_sys_id: 0,
                revision: 0,
                dedicated_video_memory: 0,
                dedicated_system_memory: 0,
                shared_system_memory: 0,
                adapter_luid: AdapterLuid {
                    low_part: 0,
                    high_part: 0,
                },
            };
            let hr = unsafe { get_desc(adapter.0, &mut legacy_desc) };
            assert_eq!(hr, 0, "IDXGIAdapter::GetDesc failed: HRESULT {hr:#010x}");
            assert!(
                legacy_desc.description.contains(&0),
                "IDXGIAdapter::GetDesc returned a non-terminated description"
            );

            let check_interface_support: CheckInterfaceSupport =
                unsafe { transmute(*adapter_vtable.add(9)) };
            let mut driver_version = LargeInteger { quad_part: 0 };
            let hr = unsafe {
                check_interface_support(adapter.0, &IID_ID3D11_DEVICE, &mut driver_version)
            };
            match hr {
                0 => {
                    // The driver version is defined only when support succeeds;
                    // do not constrain it to any hardware-specific value.
                    let _reported_driver_version = driver_version.quad_part;
                }
                DXGI_ERROR_UNSUPPORTED => {}
                _ => panic!(
                    "IDXGIAdapter::CheckInterfaceSupport(ID3D11Device) returned \
                     unexpected HRESULT {hr:#010x}"
                ),
            }
        }

        // IDXGIAdapter1::GetDesc1 is vtable slot 10 (after IUnknown, IDXGIObject,
        // and IDXGIAdapter methods).
        let adapter_vtable = unsafe { *(adapter.0 as *mut *const *const c_void) };
        let get_desc1: GetDesc1 = unsafe { transmute(*adapter_vtable.add(10)) };
        let mut desc = AdapterDesc1 {
            description: [0; 128],
            vendor_id: 0,
            device_id: 0,
            sub_sys_id: 0,
            revision: 0,
            dedicated_video_memory: 0,
            dedicated_system_memory: 0,
            shared_system_memory: 0,
            adapter_luid: AdapterLuid {
                low_part: 0,
                high_part: 0,
            },
            flags: 0,
        };
        let hr = unsafe { get_desc1(adapter.0, &mut desc) };
        assert_eq!(
            hr, 0,
            "IDXGIAdapter1::GetDesc1({index}) failed: HRESULT {hr:#010x}"
        );
        assert!(
            desc.description.contains(&0),
            "GetDesc1({index}) returned a non-terminated description"
        );

        let Some(next_index) = index.checked_add(1) else {
            panic!("DXGI adapter enumeration index overflowed");
        };
        index = next_index;
    }

    assert!(index > 0, "adapter enumeration ended without an adapter");
}
