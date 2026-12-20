//! Native D3D10 device, device-child, and dynamic-buffer API coverage.
//!
//! This is intentionally separate from the FXC effect-disassembly fixture: the D3D10
//! runtime is loaded dynamically, and the test exercises core ID3D10Device/ID3D10Buffer
//! behavior rather than creating an effect object.

#![cfg(windows)]

use std::ffi::{c_char, c_void};
use std::ptr;

type HResult = i32;

#[repr(C)]
struct D3D10BufferDesc {
    byte_width: u32,
    usage: u32,
    bind_flags: u32,
    cpu_access_flags: u32,
    misc_flags: u32,
}

#[repr(C)]
struct D3D10SubresourceData {
    sys_mem: *const c_void,
    sys_mem_pitch: u32,
    sys_mem_slice_pitch: u32,
}

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct ComObject {
    vtable: *const *const c_void,
}

type Release = unsafe extern "system" fn(*mut ComObject) -> u32;

struct ComGuard(*mut ComObject);

impl Drop for ComGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: every D3D10 interface starts with IUnknown's three methods; this guard
            // owns the interface reference returned by the runtime and releases it exactly once.
            unsafe {
                let release: Release = std::mem::transmute(*(*self.0).vtable.add(2));
                release(self.0);
            }
        }
    }
}

type D3D10CreateDevice = unsafe extern "system" fn(
    *mut c_void,
    u32,
    *mut c_void,
    u32,
    u32,
    *mut *mut ComObject,
) -> HResult;

type D3D10CreateBuffer = unsafe extern "system" fn(
    *mut ComObject,
    *const D3D10BufferDesc,
    *const D3D10SubresourceData,
    *mut *mut ComObject,
) -> HResult;

type GetDeviceRemovedReason = unsafe extern "system" fn(*mut ComObject) -> HResult;
type DeviceSetExceptionMode = unsafe extern "system" fn(*mut ComObject, u32) -> HResult;
type DeviceGetExceptionMode = unsafe extern "system" fn(*mut ComObject) -> u32;
type DeviceClearState = unsafe extern "system" fn(*mut ComObject);
type DeviceFlush = unsafe extern "system" fn(*mut ComObject);
type BufferGetDevice = unsafe extern "system" fn(*mut ComObject, *mut *mut ComObject);
type BufferGetPrivateData =
    unsafe extern "system" fn(*mut ComObject, *const Guid, *mut u32, *mut c_void) -> HResult;
type BufferSetPrivateData =
    unsafe extern "system" fn(*mut ComObject, *const Guid, u32, *const c_void) -> HResult;
type BufferGetType = unsafe extern "system" fn(*mut ComObject, *mut u32);
type BufferSetEvictionPriority = unsafe extern "system" fn(*mut ComObject, u32);
type BufferGetEvictionPriority = unsafe extern "system" fn(*mut ComObject) -> u32;
type BufferMap = unsafe extern "system" fn(*mut ComObject, u32, u32, *mut *mut c_void) -> HResult;
type BufferUnmap = unsafe extern "system" fn(*mut ComObject);
type BufferGetDesc = unsafe extern "system" fn(*mut ComObject, *mut D3D10BufferDesc);

// Exact relevant ID3D10DeviceVtbl positions from d3d10.h: GetDeviceRemovedReason is
// slot 63, SetExceptionMode/GetExceptionMode are slots 64/65, ClearState/Flush are slots
// 69/70, and CreateBuffer is slot 71.
#[repr(C)]
struct D3D10DeviceVTable {
    methods_before_removed_reason: [*const c_void; 63],
    get_device_removed_reason: GetDeviceRemovedReason,
    set_exception_mode: DeviceSetExceptionMode,
    get_exception_mode: DeviceGetExceptionMode,
    methods_before_clear_state: [*const c_void; 3],
    clear_state: DeviceClearState,
    flush: DeviceFlush,
    create_buffer: D3D10CreateBuffer,
}

// Exact ID3D10BufferVtbl order from d3d10.h. The opaque entries retain their ABI
// positions; the methods used here have their documented signatures.
#[repr(C)]
struct D3D10BufferVTable {
    query_interface: *const c_void,
    add_ref: *const c_void,
    release: Release,
    get_device: BufferGetDevice,
    get_private_data: BufferGetPrivateData,
    set_private_data: BufferSetPrivateData,
    set_private_data_interface: *const c_void,
    get_type: BufferGetType,
    set_eviction_priority: BufferSetEvictionPriority,
    get_eviction_priority: BufferGetEvictionPriority,
    map: BufferMap,
    unmap: BufferUnmap,
    get_desc: BufferGetDesc,
}

struct Library(*mut c_void);

impl Library {
    fn load_d3d10() -> Result<Self, u32> {
        let name: Vec<u16> = "d3d10.dll".encode_utf16().chain(Some(0)).collect();
        // SAFETY: name is a nul-terminated UTF-16 DLL name as required by LoadLibraryW.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            // SAFETY: GetLastError reports the failure from the immediately preceding load.
            Err(unsafe { GetLastError() })
        } else {
            Ok(Self(module))
        }
    }

    fn create_device(&self) -> Result<D3D10CreateDevice, u32> {
        // SAFETY: the module is live and this name is nul-terminated ASCII.
        let address = unsafe { GetProcAddress(self.0, c"D3D10CreateDevice".as_ptr()) };
        if address.is_null() {
            // SAFETY: GetLastError reports the failure from the immediately preceding lookup.
            Err(unsafe { GetLastError() })
        } else {
            assert_eq!(
                std::mem::size_of::<D3D10CreateDevice>(),
                std::mem::size_of_val(&address)
            );
            // SAFETY: the export's documented d3d10.h signature is D3D10CreateDevice.
            Ok(unsafe { std::mem::transmute_copy(&address) })
        }
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        // SAFETY: this handle was returned by LoadLibraryW and is released exactly once.
        unsafe { FreeLibrary(self.0) };
    }
}

struct MappedBuffer {
    buffer: *mut ComObject,
    unmap: BufferUnmap,
}

impl Drop for MappedBuffer {
    fn drop(&mut self) {
        // SAFETY: construction follows a successful Map on this live buffer; Drop pairs it
        // with exactly one Unmap, including if a later assertion unwinds.
        unsafe { (self.unmap)(self.buffer) };
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
    fn GetLastError() -> u32;
    fn FreeLibrary(module: *mut c_void) -> i32;
}

#[test]
fn d3d10_warp_dynamic_buffer_creation_child_and_map() {
    let library = match Library::load_d3d10() {
        Ok(library) => library,
        Err(error) => {
            eprintln!("skip: LoadLibraryW(d3d10.dll) failed with Win32 error {error}");
            return;
        }
    };
    let create_device = match library.create_device() {
        Ok(create_device) => create_device,
        Err(error) => {
            eprintln!("skip: GetProcAddress(D3D10CreateDevice) failed with Win32 error {error}");
            return;
        }
    };

    // Values from d3d10misc.h and d3d10.h respectively.
    const D3D10_DRIVER_TYPE_WARP: u32 = 5;
    const D3D10_SDK_VERSION: u32 = 29;
    // DXGI_ERROR_UNSUPPORTED, and E_INVALIDARG (used by older runtimes when the WARP
    // driver type is unavailable). Other failures are not treated as a capability skip.
    const DXGI_ERROR_UNSUPPORTED: u32 = 0x887a_0004;
    const E_INVALIDARG: u32 = 0x8007_0057;

    let mut raw_device = ptr::null_mut();
    // SAFETY: null adapter/software select the runtime's WARP implementation; all arguments
    // match D3D10CreateDevice in d3d10.h, and the output is guarded immediately.
    let device_hr = unsafe {
        create_device(
            ptr::null_mut(),
            D3D10_DRIVER_TYPE_WARP,
            ptr::null_mut(),
            0,
            D3D10_SDK_VERSION,
            &mut raw_device,
        )
    };
    let device = ComGuard(raw_device);
    if device_hr < 0 {
        assert!(
            device.0.is_null(),
            "failed D3D10CreateDevice returned a non-null device ({device_hr:#010x})"
        );
        let hr = device_hr as u32;
        if hr == DXGI_ERROR_UNSUPPORTED || hr == E_INVALIDARG {
            eprintln!("skip: D3D10CreateDevice(WARP) returned HRESULT {hr:#010x}");
            return;
        }
        panic!("D3D10CreateDevice(WARP) failed with HRESULT {hr:#010x}");
    }
    assert!(
        !device.0.is_null(),
        "D3D10CreateDevice succeeded with a null device"
    );

    let device_vtable = unsafe { &*((*device.0).vtable.cast::<D3D10DeviceVTable>()) };
    // d3d10.h documents S_OK when the device has not been removed; this freshly-created live
    // WARP device has not submitted work or encountered removal.
    // SAFETY: device_vtable is the live ID3D10Device vtable and the method takes only This.
    let removed_reason = unsafe { (device_vtable.get_device_removed_reason)(device.0) };
    assert_eq!(
        removed_reason, 0,
        "live ID3D10Device::GetDeviceRemovedReason should return S_OK"
    );

    let desc = D3D10BufferDesc {
        byte_width: 16,
        usage: 2,                   // D3D10_USAGE_DYNAMIC
        bind_flags: 0x1,            // D3D10_BIND_VERTEX_BUFFER
        cpu_access_flags: 0x1_0000, // D3D10_CPU_ACCESS_WRITE
        misc_flags: 0,
    };
    let mut raw_buffer = ptr::null_mut();
    // SAFETY: the device and description are live and valid; dynamic buffers may be created
    // without initial data. The returned COM reference is guarded immediately.
    let create_buffer_hr =
        unsafe { (device_vtable.create_buffer)(device.0, &desc, ptr::null(), &mut raw_buffer) };
    let buffer = ComGuard(raw_buffer);
    assert!(
        create_buffer_hr >= 0,
        "ID3D10Device::CreateBuffer failed ({create_buffer_hr:#010x})"
    );
    assert!(
        !buffer.0.is_null(),
        "ID3D10Device::CreateBuffer succeeded with a null buffer"
    );

    let buffer_vtable = unsafe { &*((*buffer.0).vtable.cast::<D3D10BufferVTable>()) };

    // ID3D10DeviceChild::GetPrivateData/SetPrivateData occupy buffer vtable slots 4 and 5.
    // Use a private GUID and payload local to this test.
    const TEST_GUID: Guid = Guid {
        data1: 0x7f2a_109d,
        data2: 0x5be1,
        data3: 0x4f26,
        data4: [0x9a, 0x83, 0x31, 0x57, 0x20, 0x64, 0xc8, 0x0b],
    };
    const PRIVATE_BYTES: [u8; 5] = [0x4b, 0x5a, 0x10, 0x00, 0xff];
    // SAFETY: the buffer is live, TEST_GUID is a valid GUID, and PRIVATE_BYTES is readable.
    let set_private_hr = unsafe {
        (buffer_vtable.set_private_data)(
            buffer.0,
            &TEST_GUID,
            PRIVATE_BYTES.len() as u32,
            PRIVATE_BYTES.as_ptr().cast(),
        )
    };
    assert_eq!(
        set_private_hr, 0,
        "ID3D10DeviceChild::SetPrivateData should accept the test payload"
    );

    const DXGI_ERROR_MORE_DATA: u32 = 0x887a_0003;
    let mut short_buffer = [0u8; PRIVATE_BYTES.len() - 1];
    let mut short_size = short_buffer.len() as u32;
    // SAFETY: short_buffer is writable for short_size bytes; the method updates the size with
    // the required number of bytes when the supplied storage is insufficient.
    let short_hr = unsafe {
        (buffer_vtable.get_private_data)(
            buffer.0,
            &TEST_GUID,
            &mut short_size,
            short_buffer.as_mut_ptr().cast(),
        )
    };
    assert_eq!(
        short_hr as u32, DXGI_ERROR_MORE_DATA,
        "undersized ID3D10DeviceChild::GetPrivateData should report DXGI_ERROR_MORE_DATA"
    );
    assert_eq!(short_size as usize, PRIVATE_BYTES.len());

    let mut returned_private_bytes = [0u8; PRIVATE_BYTES.len()];
    let mut returned_private_size = returned_private_bytes.len() as u32;
    // SAFETY: returned_private_bytes has sufficient writable storage and the GUID was set above.
    let get_private_hr = unsafe {
        (buffer_vtable.get_private_data)(
            buffer.0,
            &TEST_GUID,
            &mut returned_private_size,
            returned_private_bytes.as_mut_ptr().cast(),
        )
    };
    assert_eq!(
        get_private_hr, 0,
        "ID3D10DeviceChild::GetPrivateData should retrieve the test payload"
    );
    assert_eq!(returned_private_size as usize, PRIVATE_BYTES.len());
    assert_eq!(returned_private_bytes, PRIVATE_BYTES);

    const D3D10_RESOURCE_DIMENSION_BUFFER: u32 = 1;
    let mut resource_dimension = 0;
    // ID3D10Buffer inherits ID3D10Resource::GetType at vtable slot 7.
    // SAFETY: the buffer is live and resource_dimension is writable.
    unsafe { (buffer_vtable.get_type)(buffer.0, &mut resource_dimension) };
    assert_eq!(
        resource_dimension, D3D10_RESOURCE_DIMENSION_BUFFER,
        "ID3D10Buffer::GetType should report D3D10_RESOURCE_DIMENSION_BUFFER"
    );

    // ID3D10Resource::SetEvictionPriority/GetEvictionPriority occupy slots 8 and 9.
    // Preserve the runtime-provided value rather than assuming an OS-specific default.
    // SAFETY: both methods operate on this live ID3D10Buffer.
    let initial_priority = unsafe { (buffer_vtable.get_eviction_priority)(buffer.0) };
    unsafe { (buffer_vtable.set_eviction_priority)(buffer.0, initial_priority) };
    let preserved_priority = unsafe { (buffer_vtable.get_eviction_priority)(buffer.0) };
    assert_eq!(
        preserved_priority, initial_priority,
        "ID3D10Resource eviction-priority round-trip should preserve the value"
    );

    let mut returned_desc = D3D10BufferDesc {
        byte_width: 0,
        usage: 0,
        bind_flags: 0,
        cpu_access_flags: 0,
        misc_flags: 0,
    };
    // SAFETY: the buffer is a live ID3D10Buffer and returned_desc is writable.
    unsafe { (buffer_vtable.get_desc)(buffer.0, &mut returned_desc) };
    assert_eq!(returned_desc.byte_width, desc.byte_width);
    assert_eq!(returned_desc.usage, desc.usage);
    assert_eq!(returned_desc.bind_flags, desc.bind_flags);
    assert_eq!(returned_desc.cpu_access_flags, desc.cpu_access_flags);
    assert_eq!(returned_desc.misc_flags, desc.misc_flags);

    let mut raw_child_device = ptr::null_mut();
    // SAFETY: GetDevice is the documented ID3D10DeviceChild method; its returned interface
    // carries a new COM reference and is guarded immediately.
    unsafe { (buffer_vtable.get_device)(buffer.0, &mut raw_child_device) };
    let child_device = ComGuard(raw_child_device);
    assert!(
        !child_device.0.is_null(),
        "ID3D10Buffer::GetDevice returned a null device"
    );

    let mut mapped_ptr = ptr::null_mut();
    // D3D10_MAP_WRITE_DISCARD = 4; dynamic CPU-write buffers permit this map mode.
    // SAFETY: the buffer has the required dynamic usage and CPU-write access flags.
    let map_hr = unsafe { (buffer_vtable.map)(buffer.0, 4, 0, &mut mapped_ptr) };
    assert_eq!(
        map_hr, 0,
        "ID3D10Buffer::Map(WRITE_DISCARD) failed ({map_hr:#010x})"
    );
    let _mapped = MappedBuffer {
        buffer: buffer.0,
        unmap: buffer_vtable.unmap,
    };
    assert!(
        !mapped_ptr.is_null(),
        "successful ID3D10Buffer::Map returned a null data pointer"
    );
    // SAFETY: Map succeeded for a 16-byte buffer; mapped_ptr points to at least ByteWidth
    // writable bytes until the MappedBuffer guard unmaps it.
    unsafe {
        ptr::copy_nonoverlapping(
            [
                0x10_u8, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xa0, 0xb0, 0xc0, 0xd0,
                0xe0, 0xf0, 0x00,
            ]
            .as_ptr(),
            mapped_ptr.cast::<u8>(),
            16,
        );
    }

    // Exercise the device status/configuration methods only after the resource checks.
    // d3d10.h places SetExceptionMode/GetExceptionMode at device vtable slots 64/65.
    // SAFETY: device_vtable is the live ID3D10Device vtable; zero is a valid RaiseFlags value.
    let set_exception_hr = unsafe { (device_vtable.set_exception_mode)(device.0, 0) };
    assert_eq!(
        set_exception_hr, 0,
        "ID3D10Device::SetExceptionMode(0) should succeed"
    );
    // SAFETY: getter takes only the live device and returns its current UINT mode.
    let exception_mode = unsafe { (device_vtable.get_exception_mode)(device.0) };
    assert_eq!(
        exception_mode, 0,
        "ID3D10Device::GetExceptionMode should return the mode just set"
    );

    // d3d10.h declares ID3D10Device::Flush as a void method at vtable slot 70.
    // SAFETY: device_vtable is the live ID3D10Device vtable and Flush takes only This.
    unsafe { (device_vtable.flush)(device.0) };

    // d3d10.h declares ID3D10Device::ClearState as void(This) at vtable slot 69.
    // SAFETY: device_vtable is the live ID3D10Device vtable and ClearState takes only This.
    unsafe { (device_vtable.clear_state)(device.0) };
}
