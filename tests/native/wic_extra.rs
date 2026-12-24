#![cfg(windows)]
#![allow(non_snake_case)]

use std::ffi::c_void;

use winapi::shared::guiddef::GUID;
use winapi::shared::winerror::HRESULT;
use winapi::um::ocidl::IPropertyBag2;
use winapi::um::unknwnbase::{IUnknown, IUnknownVtbl};
use winapi::um::wincodec::{
    IWICBitmapFrameDecode, IWICBitmapFrameEncode, IWICBitmapSource,
    IWICBitmapSourceTransformVtbl, IWICBitmapSourceVtbl, IWICColorContext,
    IWICImagingFactory2Vtbl, WICBitmapTransformOptions,
    WICPixelFormatGUID, WICRect,
};

use crate::native::wic::guid;

pub type WICBitmapToneMappingMode = u32;

#[repr(C)]
pub struct IWICImagingFactory3 {
    lpVtbl: *const IWICImagingFactory3Vtbl,
}
#[repr(C)]
pub struct IWICImagingFactory3Vtbl {
    parent: IWICImagingFactory2Vtbl,
    CreateBitmapToneMapper: unsafe extern "system" fn(
        *mut IWICImagingFactory3,
        *mut *mut IWICBitmapToneMapper,
    ) -> HRESULT,
}
impl IWICImagingFactory3 {
    pub unsafe fn CreateBitmapToneMapper(
        &self,
        tone_mapper: *mut *mut IWICBitmapToneMapper,
    ) -> HRESULT {
        unsafe { ((*self.lpVtbl).CreateBitmapToneMapper)(self as *const _ as *mut _, tone_mapper) }
    }
}

#[repr(C)]
pub struct IWICBitmapToneMapper {
    lpVtbl: *const IWICBitmapToneMapperVtbl,
}
#[repr(C)]
pub struct IWICBitmapToneMapperVtbl {
    parent: IWICBitmapSourceVtbl,
    InitializeForHdrTarget: unsafe extern "system" fn(
        *mut IWICBitmapToneMapper,
        *const IWICBitmapSource,
        *const WICPixelFormatGUID,
        f32,
        f32,
        WICBitmapToneMappingMode,
    ) -> HRESULT,
    InitializeForSdrTarget: unsafe extern "system" fn(
        *mut IWICBitmapToneMapper,
        *const IWICBitmapSource,
        *const WICPixelFormatGUID,
        WICBitmapToneMappingMode,
    ) -> HRESULT,
}
impl IWICBitmapToneMapper {
    pub unsafe fn InitializeForHdrTarget(
        &self,
        source: *const IWICBitmapSource,
        format: *const WICPixelFormatGUID,
        luminance: f32,
        white_level: f32,
        mode: WICBitmapToneMappingMode,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).InitializeForHdrTarget)(
                self as *const _ as *mut _,
                source,
                format,
                luminance,
                white_level,
                mode,
            )
        }
    }
    pub unsafe fn InitializeForSdrTarget(
        &self,
        source: *const IWICBitmapSource,
        format: *const WICPixelFormatGUID,
        mode: WICBitmapToneMappingMode,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).InitializeForSdrTarget)(self as *const _ as *mut _, source, format, mode)
        }
    }
}

#[repr(C)]
pub struct IWICBitmapSourceTransform2 {
    lpVtbl: *const IWICBitmapSourceTransform2Vtbl,
}
#[repr(C)]
pub struct IWICBitmapSourceTransform2Vtbl {
    parent: IWICBitmapSourceTransformVtbl,
    GetColorContextsForPixelFormat: unsafe extern "system" fn(
        *mut IWICBitmapSourceTransform2,
        *const WICPixelFormatGUID,
        u32,
        *mut *mut IWICColorContext,
        *mut u32,
    ) -> HRESULT,
}
impl IWICBitmapSourceTransform2 {
    pub unsafe fn GetColorContextsForPixelFormat(
        &self,
        format: *const WICPixelFormatGUID,
        count: u32,
        contexts: *mut *mut IWICColorContext,
        actual: *mut u32,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetColorContextsForPixelFormat)(
                self as *const _ as *mut _,
                format,
                count,
                contexts,
                actual,
            )
        }
    }
}

#[repr(C)]
pub struct IWICBitmapFrameChainReader {
    lpVtbl: *const IWICBitmapFrameChainReaderVtbl,
}
#[repr(C)]
pub struct IWICBitmapFrameChainReaderVtbl {
    parent: IUnknownVtbl,
    GetChainedFrameCount: unsafe extern "system" fn(
        *mut IWICBitmapFrameChainReader,
        u32,
        *mut u32,
    ) -> HRESULT,
    GetChainedFrame: unsafe extern "system" fn(
        *mut IWICBitmapFrameChainReader,
        u32,
        u32,
        *mut *mut IWICBitmapFrameDecode,
    ) -> HRESULT,
}
impl IWICBitmapFrameChainReader {
    pub unsafe fn GetChainedFrameCount(&self, chain_type: u32, count: *mut u32) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetChainedFrameCount)(self as *const _ as *mut _, chain_type, count)
        }
    }
    pub unsafe fn GetChainedFrame(
        &self,
        chain_type: u32,
        index: u32,
        frame: *mut *mut IWICBitmapFrameDecode,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetChainedFrame)(self as *const _ as *mut _, chain_type, index, frame)
        }
    }
}

#[repr(C)]
pub struct IWICBitmapFrameChainWriter {
    lpVtbl: *const IWICBitmapFrameChainWriterVtbl,
}
#[repr(C)]
pub struct IWICBitmapFrameChainWriterVtbl {
    parent: IUnknownVtbl,
    AppendFrameToChain: unsafe extern "system" fn(
        *mut IWICBitmapFrameChainWriter,
        u32,
        *mut *mut IWICBitmapFrameEncode,
        *mut *mut IPropertyBag2,
    ) -> HRESULT,
    DoesSupportChainType: unsafe extern "system" fn(
        *mut IWICBitmapFrameChainWriter,
        u32,
        *mut i32,
    ) -> HRESULT,
}
impl IWICBitmapFrameChainWriter {
    pub unsafe fn AppendFrameToChain(
        &self,
        chain_type: u32,
        frame: *mut *mut IWICBitmapFrameEncode,
        options: *mut *mut IPropertyBag2,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).AppendFrameToChain)(self as *const _ as *mut _, chain_type, frame, options)
        }
    }
    pub unsafe fn DoesSupportChainType(&self, chain_type: u32, supported: *mut i32) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).DoesSupportChainType)(self as *const _ as *mut _, chain_type, supported)
        }
    }
}

#[repr(C)]
pub struct IWICDisplayAdaptationControl {
    lpVtbl: *const IWICDisplayAdaptationControlVtbl,
}
#[repr(C)]
pub struct IWICDisplayAdaptationControlVtbl {
    parent: IUnknownVtbl,
    DoesSupportChangingMaxLuminance: unsafe extern "system" fn(
        *mut IWICDisplayAdaptationControl,
        *const WICPixelFormatGUID,
        *mut i32,
    ) -> HRESULT,
    SetDisplayMaxLuminance:
        unsafe extern "system" fn(*mut IWICDisplayAdaptationControl, f32) -> HRESULT,
    GetDisplayMaxLuminance: unsafe extern "system" fn(
        *mut IWICDisplayAdaptationControl,
        *mut f32,
    ) -> HRESULT,
}
impl IWICDisplayAdaptationControl {
    pub unsafe fn DoesSupportChangingMaxLuminance(
        &self,
        format: *const WICPixelFormatGUID,
        supported: *mut i32,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).DoesSupportChangingMaxLuminance)(
                self as *const _ as *mut _,
                format,
                supported,
            )
        }
    }
    pub unsafe fn SetDisplayMaxLuminance(&self, luminance: f32) -> HRESULT {
        unsafe { ((*self.lpVtbl).SetDisplayMaxLuminance)(self as *const _ as *mut _, luminance) }
    }
    pub unsafe fn GetDisplayMaxLuminance(&self, luminance: *mut f32) -> HRESULT {
        unsafe { ((*self.lpVtbl).GetDisplayMaxLuminance)(self as *const _ as *mut _, luminance) }
    }
}

#[repr(C)]
pub struct IWICDisplayAdaptationControl2 {
    lpVtbl: *const IWICDisplayAdaptationControl2Vtbl,
}
#[repr(C)]
pub struct IWICDisplayAdaptationControl2Vtbl {
    parent: IWICDisplayAdaptationControlVtbl,
    SetSdrWhiteLevel:
        unsafe extern "system" fn(*mut IWICDisplayAdaptationControl2, f32) -> HRESULT,
    GetSdrWhiteLevel:
        unsafe extern "system" fn(*mut IWICDisplayAdaptationControl2, *mut f32) -> HRESULT,
    SetToneMappingMode: unsafe extern "system" fn(
        *mut IWICDisplayAdaptationControl2,
        WICBitmapToneMappingMode,
    ) -> HRESULT,
    GetToneMappingMode: unsafe extern "system" fn(
        *mut IWICDisplayAdaptationControl2,
        *mut WICBitmapToneMappingMode,
    ) -> HRESULT,
    DoesSupportToneMappingMode: unsafe extern "system" fn(
        *mut IWICDisplayAdaptationControl2,
        WICBitmapToneMappingMode,
        *mut i32,
    ) -> HRESULT,
}
impl IWICDisplayAdaptationControl2 {
    pub unsafe fn SetSdrWhiteLevel(&self, white_level: f32) -> HRESULT {
        unsafe { ((*self.lpVtbl).SetSdrWhiteLevel)(self as *const _ as *mut _, white_level) }
    }
    pub unsafe fn GetSdrWhiteLevel(&self, white_level: *mut f32) -> HRESULT {
        unsafe { ((*self.lpVtbl).GetSdrWhiteLevel)(self as *const _ as *mut _, white_level) }
    }
    pub unsafe fn SetToneMappingMode(&self, mode: WICBitmapToneMappingMode) -> HRESULT {
        unsafe { ((*self.lpVtbl).SetToneMappingMode)(self as *const _ as *mut _, mode) }
    }
    pub unsafe fn GetToneMappingMode(&self, mode: *mut WICBitmapToneMappingMode) -> HRESULT {
        unsafe { ((*self.lpVtbl).GetToneMappingMode)(self as *const _ as *mut _, mode) }
    }
    pub unsafe fn DoesSupportToneMappingMode(
        &self,
        mode: WICBitmapToneMappingMode,
        supported: *mut i32,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).DoesSupportToneMappingMode)(self as *const _ as *mut _, mode, supported)
        }
    }
}

#[repr(C)]
pub struct IWICD3DTextureSource {
    lpVtbl: *const IWICD3DTextureSourceVtbl,
}
#[repr(C)]
pub struct IWICD3DTextureSourceVtbl {
    parent: IUnknownVtbl,
    GetTexture: unsafe extern "system" fn(
        *mut IWICD3DTextureSource,
        *mut IUnknown,
        *const IPropertyBag2,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
    GetTransformedTexture: unsafe extern "system" fn(
        *mut IWICD3DTextureSource,
        *const WICRect,
        u32,
        u32,
        *const WICPixelFormatGUID,
        WICBitmapTransformOptions,
        *mut IUnknown,
        *const IPropertyBag2,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
    DoesSupportD3DDeviceType: unsafe extern "system" fn(
        *mut IWICD3DTextureSource,
        *const GUID,
        *mut i32,
    ) -> HRESULT,
    GetD3DTextureOptions: unsafe extern "system" fn(
        *mut IWICD3DTextureSource,
        *mut *mut IPropertyBag2,
    ) -> HRESULT,
}
impl IWICD3DTextureSource {
    pub unsafe fn GetTexture(
        &self,
        device: *mut IUnknown,
        options: *const IPropertyBag2,
        iid: *const GUID,
        texture: *mut *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetTexture)(self as *const _ as *mut _, device, options, iid, texture)
        }
    }
    pub unsafe fn GetTransformedTexture(
        &self,
        rect: *const WICRect,
        width: u32,
        height: u32,
        format: *const WICPixelFormatGUID,
        transform: WICBitmapTransformOptions,
        device: *mut IUnknown,
        options: *const IPropertyBag2,
        iid: *const GUID,
        texture: *mut *mut c_void,
    ) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).GetTransformedTexture)(
                self as *const _ as *mut _,
                rect,
                width,
                height,
                format,
                transform,
                device,
                options,
                iid,
                texture,
            )
        }
    }
    pub unsafe fn DoesSupportD3DDeviceType(&self, iid: *const GUID, supported: *mut i32) -> HRESULT {
        unsafe {
            ((*self.lpVtbl).DoesSupportD3DDeviceType)(self as *const _ as *mut _, iid, supported)
        }
    }
    pub unsafe fn GetD3DTextureOptions(&self, options: *mut *mut IPropertyBag2) -> HRESULT {
        unsafe { ((*self.lpVtbl).GetD3DTextureOptions)(self as *const _ as *mut _, options) }
    }
}

pub const IID_IWICIMAGINGFACTORY3_VALUE: GUID =
    guid(0x489b3d8b, 0x624a, 0x4258, [0xb6, 0x78, 0x7e, 0xec, 0xe7, 0x0f, 0x29, 0x9d]);
pub const IID_IWICBITMAPTONEMAPPER_VALUE: GUID =
    guid(0x44728ded, 0x1edf, 0x4fe9, [0xb5, 0x0b, 0xc8, 0x9a, 0x26, 0x4c, 0x94, 0x39]);
pub const IID_IWICBITMAPSOURCETRANSFORM2_VALUE: GUID =
    guid(0xc3373fdf, 0x6d39, 0x4e5f, [0x8e, 0x79, 0xbf, 0x40, 0xc0, 0xb7, 0xed, 0x77]);
pub const IID_IWICBITMAPFRAMECHAINREADER_VALUE: GUID =
    guid(0x0c599495, 0xa120, 0x4222, [0x91, 0x30, 0xa8, 0xc2, 0x94, 0x10, 0xbd, 0x0b]);
pub const IID_IWICBITMAPFRAMECHAINWRITER_VALUE: GUID =
    guid(0x40d9ea28, 0x4768, 0x47b3, [0x8c, 0x12, 0x55, 0x8a, 0x48, 0xe9, 0x8e, 0x38]);
pub const IID_IWICDISPLAYADAPTATIONCONTROL_VALUE: GUID =
    guid(0xde9d91d2, 0x70b4, 0x4f41, [0x83, 0x6c, 0x25, 0xfc, 0xd3, 0x96, 0x26, 0xd3]);
pub const IID_IWICDISPLAYADAPTATIONCONTROL2_VALUE: GUID =
    guid(0xd7508d29, 0x3ab7, 0x447e, [0xa6, 0x76, 0x4d, 0x80, 0xd7, 0xde, 0x72, 0x6b]);
pub const IID_IWICD3DTEXTURESOURCE_VALUE: GUID =
    guid(0xcaf65cc4, 0x8ebe, 0x4718, [0xa2, 0x1f, 0x8d, 0xbf, 0x40, 0xbb, 0x7e, 0x25]);
