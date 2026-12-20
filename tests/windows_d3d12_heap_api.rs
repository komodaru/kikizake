//! Native D3D12 heap creation and descriptor-return coverage using WARP.
//!
//! DXGI and D3D12 are loaded dynamically so the test has no link-time runtime
//! dependency and does not rely on a hardware adapter.

#![cfg(windows)]

use std::{
    ffi::c_void,
    mem::{align_of, offset_of, size_of, transmute},
    ptr,
};

type HResult = i32;

#[repr(C)]
#[derive(Clone, Copy)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const IID_DXGI_FACTORY4: Guid = Guid {
    data1: 0x1bc6_ea02,
    data2: 0xef36,
    data3: 0x464f,
    data4: [0xbf, 0x0c, 0x21, 0xca, 0x39, 0xe5, 0x16, 0x8a],
};
const IID_DXGI_ADAPTER: Guid = Guid {
    data1: 0x2903_8f61,
    data2: 0x3839,
    data3: 0x4626,
    data4: [0x91, 0xfd, 0x08, 0x68, 0x79, 0x01, 0x1a, 0x05],
};
const IID_D3D12_DEVICE: Guid = Guid {
    data1: 0x1898_19f1,
    data2: 0x1db6,
    data3: 0x4b57,
    data4: [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7],
};
const IID_D3D12_HEAP: Guid = Guid {
    data1: 0x6b3b_2502,
    data2: 0x6e51,
    data3: 0x45b3,
    data4: [0x90, 0xee, 0x98, 0x84, 0x26, 0x5e, 0x8d, 0xf3],
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

struct Module(*mut c_void);

impl Module {
    fn load(name: &'static [u8], description: &str) -> Option<Self> {
        // SAFETY: `name` is a nul-terminated DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        if module.is_null() {
            eprintln!("skipped: {description} is unavailable");
            None
        } else {
            Some(Self(module))
        }
    }

    fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module is live and `name` is a nul-terminated export name.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        // SAFETY: this handle came from LoadLibraryA and is released once.
        unsafe { FreeLibrary(self.0) };
    }
}

/// Owns one COM interface reference and releases it on every exit path.
struct ComPtr(*mut c_void);

impl ComPtr {
    fn null() -> Self {
        Self(ptr::null_mut())
    }

    fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        &mut self.0
    }

    fn as_ptr(&self) -> *mut c_void {
        self.0
    }

    fn is_null(&self) -> bool {
        self.0.is_null()
    }
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the guard owns a live COM interface; IUnknown::Release is slot 2.
            unsafe {
                let vtable = *(self.0 as *mut *const *const c_void);
                let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                    transmute(*vtable.add(2));
                release(self.0);
            }
        }
    }
}

/// D3D12_HEAP_PROPERTIES as declared in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
struct HeapProperties {
    type_: i32,
    cpu_page_property: i32,
    memory_pool_preference: i32,
    creation_node_mask: u32,
    visible_node_mask: u32,
}

/// D3D12_HEAP_DESC as declared in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
struct HeapDesc {
    size_in_bytes: u64,
    properties: HeapProperties,
    alignment: u64,
    flags: i32,
}

#[test]
fn d3d12_default_heap_create_get_desc_and_get_device() {
    // Check the SDK C layout explicitly, including the trailing alignment field.
    assert_eq!(size_of::<HeapProperties>(), 20);
    assert_eq!(align_of::<HeapProperties>(), 4);
    assert_eq!(offset_of!(HeapProperties, type_), 0);
    assert_eq!(offset_of!(HeapProperties, cpu_page_property), 4);
    assert_eq!(offset_of!(HeapProperties, memory_pool_preference), 8);
    assert_eq!(offset_of!(HeapProperties, creation_node_mask), 12);
    assert_eq!(offset_of!(HeapProperties, visible_node_mask), 16);
    assert_eq!(size_of::<HeapDesc>(), 48);
    assert_eq!(align_of::<HeapDesc>(), 8);
    assert_eq!(offset_of!(HeapDesc, size_in_bytes), 0);
    assert_eq!(offset_of!(HeapDesc, properties), 8);
    assert_eq!(offset_of!(HeapDesc, alignment), 32);
    assert_eq!(offset_of!(HeapDesc, flags), 40);

    let Some(d3d12) = Module::load(b"d3d12.dll\0", "optional d3d12.dll") else {
        return;
    };
    let Some(create_d3d12_address) = d3d12.proc(b"D3D12CreateDevice\0") else {
        eprintln!("skipped: D3D12CreateDevice entrypoint is unavailable");
        return;
    };
    let Some(dxgi) = Module::load(b"dxgi.dll\0", "optional dxgi.dll") else {
        return;
    };
    let Some(create_factory_address) = dxgi.proc(b"CreateDXGIFactory1\0") else {
        eprintln!("skipped: CreateDXGIFactory1 entrypoint is unavailable");
        return;
    };

    type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
    type EnumWarpAdapter =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
    type CreateD3d12 =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> HResult;
    type CreateHeap = unsafe extern "system" fn(
        *mut c_void,
        *const HeapDesc,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult;
    type GetDevice =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
    // llvm-mingw's d3d12.h uses WIDL_EXPLICIT_AGGREGATE_RETURNS: the C++
    // D3D12_HEAP_DESC-by-value GetDesc is represented on gnullvm as an explicit
    // result pointer, with that pointer returned by the ABI thunk.
    type GetDesc = unsafe extern "system" fn(*mut c_void, *mut HeapDesc) -> *mut HeapDesc;

    // SAFETY: the addresses are exports with the documented Windows system ABI.
    let create_factory: CreateFactory = unsafe { transmute(create_factory_address) };
    // SAFETY: the address is the documented D3D12CreateDevice export.
    let create_d3d12: CreateD3d12 = unsafe { transmute(create_d3d12_address) };

    let mut factory = ComPtr::null();
    // SAFETY: request IDXGIFactory4 and provide writable storage for its interface pointer.
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    assert!(hr >= 0, "CreateDXGIFactory1 failed: HRESULT {hr:#010x}");
    assert!(!factory.is_null(), "CreateDXGIFactory1 returned null");

    // IDXGIFactory4::EnumWarpAdapter is vtable slot 27 in dxgi.h.
    let factory_vtable = unsafe { *(factory.as_ptr() as *mut *const *const c_void) };
    // SAFETY: slot 27 has the EnumWarpAdapter signature from dxgi.h.
    let enum_warp_adapter: EnumWarpAdapter = unsafe { transmute(*factory_vtable.add(27)) };
    let mut adapter = ComPtr::null();
    // SAFETY: request IDXGIAdapter and provide writable output storage.
    let hr =
        unsafe { enum_warp_adapter(factory.as_ptr(), &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    assert!(hr >= 0, "EnumWarpAdapter failed: HRESULT {hr:#010x}");
    assert!(!adapter.is_null(), "EnumWarpAdapter returned null");

    let mut device = ComPtr::null();
    // SAFETY: create the device on the WARP adapter at the broadly supported 11.0 level.
    let hr = unsafe {
        create_d3d12(
            adapter.as_ptr(),
            0xb000, // D3D_FEATURE_LEVEL_11_0
            &IID_D3D12_DEVICE,
            device.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "D3D12CreateDevice(WARP) failed: HRESULT {hr:#010x}"
    );
    assert!(!device.is_null(), "D3D12CreateDevice returned null");

    let heap_desc = HeapDesc {
        size_in_bytes: 64 * 1024,
        properties: HeapProperties {
            type_: 1,                  // D3D12_HEAP_TYPE_DEFAULT
            cpu_page_property: 0,      // D3D12_CPU_PAGE_PROPERTY_UNKNOWN
            memory_pool_preference: 0, // D3D12_MEMORY_POOL_UNKNOWN
            creation_node_mask: 1,
            visible_node_mask: 1,
        },
        alignment: 0,
        flags: 0, // D3D12_HEAP_FLAG_NONE
    };

    // ID3D12Device::CreateHeap is vtable slot 28 in d3d12.h.
    let device_vtable = unsafe { *(device.as_ptr() as *mut *const *const c_void) };
    // SAFETY: slot 28 is CreateHeap with this descriptor/IID/output signature.
    let create_heap: CreateHeap = unsafe { transmute(*device_vtable.add(28)) };
    let mut heap = ComPtr::null();
    // SAFETY: heap_desc is a valid small default heap description and all output pointers are valid.
    let hr = unsafe {
        create_heap(
            device.as_ptr(),
            &heap_desc,
            &IID_D3D12_HEAP,
            heap.as_mut_ptr(),
        )
    };
    assert!(
        hr >= 0,
        "ID3D12Device::CreateHeap failed: HRESULT {hr:#010x}"
    );
    assert!(
        !heap.is_null(),
        "CreateHeap succeeded with a null ID3D12Heap"
    );

    // ID3D12Heap inherits ID3D12DeviceChild::GetDevice at slot 7 and declares
    // GetDesc at slot 8 (IUnknown + ID3D12Object + DeviceChild).
    let heap_vtable = unsafe { *(heap.as_ptr() as *mut *const *const c_void) };
    // SAFETY: slot 7 is the inherited HRESULT GetDevice(REFIID, void**) method.
    let get_device: GetDevice = unsafe { transmute(*heap_vtable.add(7)) };
    let mut returned_device = ComPtr::null();
    // SAFETY: request the same ID3D12Device interface and provide writable output storage.
    let hr = unsafe {
        get_device(
            heap.as_ptr(),
            &IID_D3D12_DEVICE,
            returned_device.as_mut_ptr(),
        )
    };
    assert!(hr >= 0, "ID3D12Heap::GetDevice failed: HRESULT {hr:#010x}");
    assert!(
        !returned_device.is_null(),
        "ID3D12Heap::GetDevice succeeded with a null device"
    );
    assert_eq!(
        returned_device.as_ptr(),
        device.as_ptr(),
        "GetDevice should return the creating ID3D12Device interface"
    );

    // SAFETY: slot 8 is ID3D12Heap::GetDesc; HeapDesc is the verified SDK layout.
    let get_desc: GetDesc = unsafe { transmute(*heap_vtable.add(8)) };
    let mut returned_desc = std::mem::MaybeUninit::<HeapDesc>::uninit();
    // SAFETY: the explicit aggregate-result pointer is writable; success initializes it.
    let result_pointer = unsafe { get_desc(heap.as_ptr(), returned_desc.as_mut_ptr()) };
    assert_eq!(
        result_pointer,
        returned_desc.as_mut_ptr(),
        "gnullvm aggregate-return thunk should return the explicit output pointer"
    );
    // SAFETY: GetDesc returned the caller-supplied output pointer.
    let returned_desc = unsafe { returned_desc.assume_init() };
    assert_eq!(returned_desc.size_in_bytes, heap_desc.size_in_bytes);
    assert_eq!(returned_desc.properties.type_, 1); // DEFAULT
    assert_eq!(returned_desc.properties.cpu_page_property, 0); // UNKNOWN
    assert_eq!(returned_desc.properties.memory_pool_preference, 0); // UNKNOWN
    assert_eq!(returned_desc.properties.creation_node_mask, 1);
    assert_eq!(returned_desc.properties.visible_node_mask, 1);
    assert_eq!(
        returned_desc.alignment,
        64 * 1024,
        "zero requested alignment should resolve to the default 64 KiB placement alignment"
    );
    assert_eq!(returned_desc.flags, 0); // NONE
}
