//! Shared `E_NOTIMPL` implementations for common COM contract-test base interfaces.
//!
//! Generated COM contract tests independently implement the same automation base interfaces.
//! Keeping those implementations in macros avoids copying their large method bodies into every
//! integration-test source while still compiling a distinct implementation into each test crate.

#[macro_export]
macro_rules! impl_com_contract_idispatch {
    ($ty:ty) => {
        impl ::windows::Win32::System::Com::IDispatch_Impl for $ty {
            fn GetTypeInfoCount(&self) -> ::windows_core::Result<u32> {
                self.not_implemented()
            }

            fn GetTypeInfo(
                &self,
                itinfo: u32,
                lcid: u32,
            ) -> ::windows_core::Result<::windows::Win32::System::Com::ITypeInfo> {
                self.not_implemented()
            }

            fn GetIDsOfNames(
                &self,
                riid: *const ::windows_core::GUID,
                rgsznames: *const ::windows_core::PCWSTR,
                cnames: u32,
                lcid: u32,
                rgdispid: *mut i32,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn Invoke(
                &self,
                dispidmember: i32,
                riid: *const ::windows_core::GUID,
                lcid: u32,
                wflags: ::windows::Win32::System::Com::DISPATCH_FLAGS,
                pdispparams: *const ::windows::Win32::System::Com::DISPPARAMS,
                pvarresult: *mut ::windows::Win32::System::Variant::VARIANT,
                pexcepinfo: *mut ::windows::Win32::System::Com::EXCEPINFO,
                puargerr: *mut u32,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }
        }
    };
}
