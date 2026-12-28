use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

pub struct Module(HMODULE);

impl Module {
    pub fn load(name: &'static [u8]) -> Option<Self> {
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    pub fn proc(&self, name: &'static [u8]) -> Option<*mut core::ffi::c_void> {
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        address.map(|proc| proc as *mut core::ffi::c_void)
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}
