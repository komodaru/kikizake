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

#[macro_export]
macro_rules! impl_com_contract_isequentialstream {
    ($ty:ty) => {
        impl ::windows::Win32::System::Com::ISequentialStream_Impl for $ty {
            fn Read(
                &self,
                pv: *mut core::ffi::c_void,
                cb: u32,
                pcbread: *mut u32,
            ) -> ::windows_core::HRESULT {
                self.invocations.fetch_add(1, Ordering::Relaxed);
                Default::default()
            }

            fn Write(
                &self,
                pv: *const core::ffi::c_void,
                cb: u32,
                pcbwritten: *mut u32,
            ) -> ::windows_core::HRESULT {
                self.invocations.fetch_add(1, Ordering::Relaxed);
                Default::default()
            }
        }
    };
}

#[macro_export]
macro_rules! impl_com_contract_istream {
    ($ty:ty) => {
        impl ::windows::Win32::System::Com::IStream_Impl for $ty {
            fn Seek(
                &self,
                dlibmove: i64,
                dworigin: ::windows::Win32::System::Com::STREAM_SEEK,
                plibnewposition: *mut u64,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn SetSize(&self, libnewsize: u64) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn CopyTo(
                &self,
                pstm: ::windows_core::Ref<'_, ::windows::Win32::System::Com::IStream>,
                cb: u64,
                pcbread: *mut u64,
                pcbwritten: *mut u64,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn Commit(
                &self,
                grfcommitflags: &::windows::Win32::System::Com::STGC,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn Revert(&self) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn LockRegion(
                &self,
                liboffset: u64,
                cb: u64,
                dwlocktype: &::windows::Win32::System::Com::LOCKTYPE,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn UnlockRegion(
                &self,
                liboffset: u64,
                cb: u64,
                dwlocktype: u32,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn Stat(
                &self,
                pstatstg: *mut ::windows::Win32::System::Com::STATSTG,
                grfstatflag: &::windows::Win32::System::Com::STATFLAG,
            ) -> ::windows_core::Result<()> {
                self.not_implemented()
            }

            fn Clone(&self) -> ::windows_core::Result<::windows::Win32::System::Com::IStream> {
                self.not_implemented()
            }
        }
    };
}

#[macro_export]
macro_rules! impl_com_contract_result_method {
    (fn $name:ident(&self $(, $pn:ident : $pt:ty)* ) -> $ret:ty ;) => {
        fn $name(&self $(, $pn: $pt)*) -> $ret {
            self.not_implemented()
        }
    };
}

#[macro_export]
macro_rules! impl_com_contract_default_method {
    (fn $name:ident(&self $(, $pn:ident : $pt:ty)* ) $(-> $ret:ty)? ;) => {
        fn $name(&self $(, $pn: $pt)*) $(-> $ret)? {
            self.invocations.fetch_add(1, Ordering::Relaxed);
            Default::default()
        }
    };
}
