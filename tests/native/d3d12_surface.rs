//! Shared dynamically loaded Direct3D 12 fixtures for native API smoke tests.
//!
//! The layouts, interface IDs and vtable slots follow Microsoft's d3d12.h and
//! d3d12sdklayers.h. Dynamic library handles deliberately stay loaded for the
//! test process: COM objects created through them can outlive any local module
//! wrapper, and unloading the implementing DLL before the final Release would
//! be unsafe. Each tests/*.rs integration test is a separate crate, so this
//! module is included directly by the tests that need it.

#![allow(dead_code)]

use std::ffi::c_void;
use std::mem::transmute_copy;
use std::ptr;

pub type HResult = i32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Guid {
    pub data1: u32,
    pub data2: u16,
    pub data3: u16,
    pub data4: [u8; 8],
}

pub const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Guid {
    Guid {
        data1,
        data2,
        data3,
        data4,
    }
}

pub const IID_DXGI_FACTORY4: Guid = guid(
    0x1bc6ea02,
    0xef36,
    0x464f,
    [0xbf, 0x0c, 0x21, 0xca, 0x39, 0xe5, 0x16, 0x8a],
);
pub const IID_DXGI_ADAPTER: Guid = guid(
    0x2411e7e1,
    0x12ac,
    0x4ccf,
    [0xbd, 0x14, 0x97, 0x98, 0xe8, 0x53, 0x4d, 0xc0],
);
pub const IID_ID3D12OBJECT: Guid = guid(
    0xc4fec28f,
    0x7966,
    0x4e95,
    [0x9f, 0x94, 0xf4, 0x31, 0xcb, 0x56, 0xc3, 0xb8],
);
pub const IID_ID3D12DEVICECHILD: Guid = guid(
    0x905db94b,
    0xa00c,
    0x4140,
    [0x9d, 0xf5, 0x2b, 0x64, 0xca, 0x9e, 0xa3, 0x57],
);
pub const IID_ID3D12PAGEABLE: Guid = guid(
    0x63ee58fb,
    0x1268,
    0x4835,
    [0x86, 0xda, 0xf0, 0x08, 0xce, 0x62, 0xf0, 0xd6],
);
pub const IID_ID3D12HEAP: Guid = guid(
    0x6b3b2502,
    0x6e51,
    0x45b3,
    [0x90, 0xee, 0x98, 0x84, 0x26, 0x5e, 0x8d, 0xf3],
);
pub const IID_ID3D12HEAP1: Guid = guid(
    0x572f7389,
    0x2168,
    0x49e3,
    [0x96, 0x93, 0xd6, 0xdf, 0x58, 0x71, 0xbf, 0x6d],
);
pub const IID_ID3D12RESOURCE: Guid = guid(
    0x696442be,
    0xa72e,
    0x4059,
    [0xbc, 0x79, 0x5b, 0x5c, 0x98, 0x04, 0x0f, 0xad],
);
pub const IID_ID3D12RESOURCE1: Guid = guid(
    0x9d5e227a,
    0x4430,
    0x4161,
    [0x88, 0xb3, 0x3e, 0xca, 0x6b, 0xb1, 0x6e, 0x19],
);
pub const IID_ID3D12RESOURCE2: Guid = guid(
    0xbe36ec3b,
    0xea85,
    0x4aeb,
    [0xa4, 0x5a, 0xe9, 0xd7, 0x64, 0x04, 0xa4, 0x95],
);
pub const IID_ID3D12FENCE: Guid = guid(
    0x0a753dcf,
    0xc4d8,
    0x4b91,
    [0xad, 0xf6, 0xbe, 0x5a, 0x60, 0xd9, 0x5a, 0x76],
);
pub const IID_ID3D12FENCE1: Guid = guid(
    0x433685fe,
    0xe22b,
    0x4ca0,
    [0xa8, 0xdb, 0xb5, 0xb4, 0xf4, 0xdd, 0x0e, 0x4a],
);
pub const IID_ID3D12PIPELINESTATE: Guid = guid(
    0x765a30f3,
    0xf624,
    0x4c6f,
    [0xa8, 0x28, 0xac, 0xe9, 0x48, 0x62, 0x24, 0x45],
);
pub const IID_ID3D12PIPELINESTATE1: Guid = guid(
    0x5646804c,
    0x9638,
    0x48f7,
    [0x91, 0x82, 0xb3, 0xee, 0x5a, 0x6b, 0x60, 0xfb],
);
pub const IID_ID3D12PIPELINELIBRARY: Guid = guid(
    0xc64226a8,
    0x9201,
    0x46af,
    [0xb4, 0xcc, 0x53, 0xfb, 0x9f, 0xf7, 0x41, 0x4f],
);
pub const IID_ID3D12PIPELINELIBRARY1: Guid = guid(
    0x80eabf42,
    0x2568,
    0x4e5e,
    [0xbd, 0x82, 0xc3, 0x7f, 0x86, 0x96, 0x1d, 0xc3],
);
pub const IID_ID3D12ROOTSIGNATURE: Guid = guid(
    0xc54a6b66,
    0x72df,
    0x4ee8,
    [0x8b, 0xe5, 0xa9, 0x46, 0xa1, 0x42, 0x92, 0x14],
);
pub const IID_ID3D12COMMANDALLOCATOR: Guid = guid(
    0x6102dee4,
    0xaf59,
    0x4b09,
    [0xb9, 0x99, 0xb4, 0x4d, 0x73, 0xf0, 0x9b, 0x24],
);
pub const IID_ID3D12COMMANDLIST: Guid = guid(
    0x7116d91c,
    0xe7e4,
    0x47ce,
    [0xb8, 0xc6, 0xec, 0x81, 0x68, 0xf4, 0x37, 0xe5],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST: Guid = guid(
    0x5b160d0f,
    0xac1b,
    0x4185,
    [0x8b, 0xa8, 0xb3, 0xae, 0x42, 0xa5, 0xa4, 0x55],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST1: Guid = guid(
    0x553103fb,
    0x1fe7,
    0x4557,
    [0xbb, 0x38, 0x94, 0x6d, 0x7d, 0x0e, 0x7c, 0xa7],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST2: Guid = guid(
    0x38c3e585,
    0xff17,
    0x412c,
    [0x91, 0x50, 0x4f, 0xc6, 0xf9, 0xd7, 0x2a, 0x28],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST3: Guid = guid(
    0x6fda83a7,
    0xb84c,
    0x4e38,
    [0x9a, 0xc8, 0xc7, 0xbd, 0x22, 0x01, 0x6b, 0x3d],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST4: Guid = guid(
    0x8754318e,
    0xd3a9,
    0x4541,
    [0x98, 0xcf, 0x64, 0x5b, 0x50, 0xdc, 0x48, 0x74],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST5: Guid = guid(
    0x55050859,
    0x4024,
    0x474c,
    [0x87, 0xf5, 0x64, 0x72, 0xea, 0xee, 0x44, 0xea],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST6: Guid = guid(
    0xc3827890,
    0xe548,
    0x4cfa,
    [0x96, 0xcf, 0x56, 0x89, 0xa9, 0x37, 0x0f, 0x80],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST7: Guid = guid(
    0xdd171223,
    0x8b61,
    0x4769,
    [0x90, 0xe3, 0x16, 0x0c, 0xcd, 0xe4, 0xe2, 0xc1],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST8: Guid = guid(
    0xee936ef9,
    0x599d,
    0x4d28,
    [0x93, 0x8e, 0x23, 0xc4, 0xad, 0x05, 0xce, 0x51],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST9: Guid = guid(
    0x34ed2808,
    0xffe6,
    0x4c2b,
    [0xb1, 0x1a, 0xca, 0xbd, 0x2b, 0x0c, 0x59, 0xe1],
);
pub const IID_ID3D12GRAPHICSCOMMANDLIST10: Guid = guid(
    0x7013c015,
    0xd161,
    0x4b63,
    [0xa0, 0x8c, 0x23, 0x85, 0x52, 0xdd, 0x8a, 0xcc],
);
pub const IID_ID3D12COMMANDQUEUE: Guid = guid(
    0x0ec870a6,
    0x5d7e,
    0x4c22,
    [0x8c, 0xfc, 0x5b, 0xaa, 0xe0, 0x76, 0x16, 0xed],
);
pub const IID_ID3D12QUERYHEAP: Guid = guid(
    0x0d9658ae,
    0xed45,
    0x469e,
    [0xa6, 0x1d, 0x97, 0x0e, 0xc5, 0x83, 0xca, 0xb4],
);
pub const IID_ID3D12COMMANDSIGNATURE: Guid = guid(
    0xc36a797c,
    0xec80,
    0x4f0a,
    [0x89, 0x85, 0xa7, 0xb2, 0x47, 0x50, 0x82, 0xd1],
);
pub const IID_ID3D12DESCRIPTORHEAP: Guid = guid(
    0x8efb471d,
    0x616c,
    0x4f49,
    [0x90, 0xf7, 0x12, 0x7b, 0xb7, 0x63, 0xfa, 0x51],
);
pub const IID_ID3D12STATEOBJECT: Guid = guid(
    0x47016943,
    0xfca8,
    0x4594,
    [0x93, 0xea, 0xaf, 0x25, 0x8b, 0x55, 0x34, 0x6d],
);
pub const IID_ID3D12STATEOBJECTPROPERTIES: Guid = guid(
    0xde5fa827,
    0x9bf9,
    0x4f26,
    [0x89, 0xff, 0xd7, 0xf5, 0x6f, 0xde, 0x38, 0x60],
);
pub const IID_ID3D12STATEOBJECTPROPERTIES1: Guid = guid(
    0x460caac7,
    0x1d24,
    0x446a,
    [0xa1, 0x84, 0xca, 0x67, 0xdb, 0x49, 0x41, 0x38],
);
pub const IID_ID3D12STATEOBJECTPROPERTIES2: Guid = guid(
    0xd5e82917,
    0xf0f1,
    0x44cf,
    [0xae, 0x5e, 0xce, 0x22, 0x2d, 0xd0, 0xb8, 0x84],
);
pub const IID_ID3D12METACOMMAND: Guid = guid(
    0xdbb84c27,
    0x36ce,
    0x4fc9,
    [0xb8, 0x01, 0xf0, 0x48, 0xc4, 0x6a, 0xc5, 0x70],
);
pub const IID_ID3D12WORKGRAPHPROPERTIES: Guid = guid(
    0x065acf71,
    0xf863,
    0x4b89,
    [0x82, 0xf4, 0x02, 0xe4, 0xd5, 0x88, 0x67, 0x57],
);
pub const IID_ID3D12DEVICE: Guid = guid(
    0x189819f1,
    0x1db6,
    0x4b57,
    [0xbe, 0x54, 0x18, 0x21, 0x33, 0x9b, 0x85, 0xf7],
);
pub const IID_ID3D12DEVICE1: Guid = guid(
    0x77acce80,
    0x638e,
    0x4e65,
    [0x88, 0x95, 0xc1, 0xf2, 0x33, 0x86, 0x86, 0x3e],
);
pub const IID_ID3D12DEVICE2: Guid = guid(
    0x30baa41e,
    0xb15b,
    0x475c,
    [0xa0, 0xbb, 0x1a, 0xf5, 0xc5, 0xb6, 0x43, 0x28],
);
pub const IID_ID3D12DEVICE3: Guid = guid(
    0x81dadc15,
    0x2bad,
    0x4392,
    [0x93, 0xc5, 0x10, 0x13, 0x45, 0xc4, 0xaa, 0x98],
);
pub const IID_ID3D12DEVICE4: Guid = guid(
    0xe865df17,
    0xa9ee,
    0x46f9,
    [0xa4, 0x63, 0x30, 0x98, 0x31, 0x5a, 0xa2, 0xe5],
);
pub const IID_ID3D12DEVICE5: Guid = guid(
    0x8b4f173b,
    0x2fea,
    0x4b80,
    [0x8f, 0x58, 0x43, 0x07, 0x19, 0x1a, 0xb9, 0x5d],
);
pub const IID_ID3D12DEVICE6: Guid = guid(
    0xc70b221b,
    0x40e4,
    0x4a17,
    [0x89, 0xaf, 0x02, 0x5a, 0x07, 0x27, 0xa6, 0xdc],
);
pub const IID_ID3D12DEVICE7: Guid = guid(
    0x5c014b53,
    0x68a1,
    0x4b9b,
    [0x8b, 0xd1, 0xdd, 0x60, 0x46, 0xb9, 0x35, 0x8b],
);
pub const IID_ID3D12DEVICE8: Guid = guid(
    0x9218e6bb,
    0xf944,
    0x4f7e,
    [0xa7, 0x5c, 0xb1, 0xb2, 0xc7, 0xb7, 0x01, 0xf3],
);
pub const IID_ID3D12DEVICE9: Guid = guid(
    0x4c80e962,
    0xf032,
    0x4f60,
    [0xbc, 0x9e, 0xeb, 0xc2, 0xcf, 0xa1, 0xd8, 0x3c],
);
pub const IID_ID3D12DEVICE10: Guid = guid(
    0x517f8718,
    0xaa66,
    0x49f9,
    [0xb0, 0x2b, 0xa7, 0xab, 0x89, 0xc0, 0x60, 0x31],
);
pub const IID_ID3D12DEVICE11: Guid = guid(
    0x5405c344,
    0xd457,
    0x444e,
    [0xb4, 0xdd, 0x23, 0x66, 0xe4, 0x5a, 0xee, 0x39],
);
pub const IID_ID3D12DEVICE12: Guid = guid(
    0x5af5c532,
    0x4c91,
    0x4cd0,
    [0xb5, 0x41, 0x15, 0xa4, 0x05, 0x39, 0x5f, 0xc5],
);
pub const IID_ID3D12DEVICE13: Guid = guid(
    0x14eecffc,
    0x4df8,
    0x40f7,
    [0xa1, 0x18, 0x5c, 0x81, 0x6f, 0x45, 0x69, 0x5e],
);
pub const IID_ID3D12DEVICE14: Guid = guid(
    0x5f6e592d,
    0xd895,
    0x44c2,
    [0x8e, 0x4a, 0x88, 0xad, 0x49, 0x26, 0xd3, 0x23],
);
pub const IID_ID3D12DEBUG: Guid = guid(
    0x344488b7,
    0x6846,
    0x474b,
    [0xb9, 0x89, 0xf0, 0x27, 0x44, 0x82, 0x45, 0xe0],
);
pub const IID_ID3D12DEBUG1: Guid = guid(
    0xaffaa4ca,
    0x63fe,
    0x4d8e,
    [0xb8, 0xad, 0x15, 0x90, 0x00, 0xaf, 0x43, 0x04],
);
pub const IID_ID3D12DEBUG2: Guid = guid(
    0x93a665c4,
    0xa3b2,
    0x4e5d,
    [0xb6, 0x92, 0xa2, 0x6a, 0xe1, 0x4e, 0x33, 0x74],
);
pub const IID_ID3D12DEBUG3: Guid = guid(
    0x5cf4e58f,
    0xf671,
    0x4ff1,
    [0xa5, 0x42, 0x36, 0x86, 0xe3, 0xd1, 0x53, 0xd1],
);
pub const IID_ID3D12DEBUG4: Guid = guid(
    0x014b816e,
    0x9ec5,
    0x4a2f,
    [0xa8, 0x45, 0xff, 0xbe, 0x44, 0x1c, 0xe1, 0x3a],
);
pub const IID_ID3D12DEBUG5: Guid = guid(
    0x548d6b12,
    0x09fa,
    0x40e0,
    [0x90, 0x69, 0x5d, 0xcd, 0x58, 0x9a, 0x52, 0xc9],
);
pub const IID_ID3D12DEBUG6: Guid = guid(
    0x82a816d6,
    0x5d01,
    0x4157,
    [0x97, 0xd0, 0x49, 0x75, 0x46, 0x3f, 0xd1, 0xed],
);
pub const IID_ID3D12DEBUGDEVICE: Guid = guid(
    0x3febd6dd,
    0x4973,
    0x4787,
    [0x81, 0x94, 0xe4, 0x5f, 0x9e, 0x28, 0x92, 0x3e],
);
pub const IID_ID3D12DEBUGDEVICE1: Guid = guid(
    0xa9b71770,
    0xd099,
    0x4a65,
    [0xa6, 0x98, 0x3d, 0xee, 0x10, 0x02, 0x0f, 0x88],
);
pub const IID_ID3D12DEBUGDEVICE2: Guid = guid(
    0x60eccbc1,
    0x378d,
    0x4df1,
    [0x89, 0x4c, 0xf8, 0xac, 0x5c, 0xe4, 0xd7, 0xdd],
);
pub const IID_ID3D12DEBUGCOMMANDLIST: Guid = guid(
    0x09e0bf36,
    0x54ac,
    0x484f,
    [0x88, 0x47, 0x4b, 0xae, 0xea, 0xb6, 0x05, 0x3f],
);
pub const IID_ID3D12DEBUGCOMMANDLIST1: Guid = guid(
    0x102ca951,
    0x311b,
    0x4b01,
    [0xb1, 0x1f, 0xec, 0xb8, 0x3e, 0x06, 0x1b, 0x37],
);
pub const IID_ID3D12DEBUGCOMMANDLIST2: Guid = guid(
    0xaeb575cf,
    0x4e06,
    0x48be,
    [0xba, 0x3b, 0xc4, 0x50, 0xfc, 0x96, 0x65, 0x2e],
);
pub const IID_ID3D12DEBUGCOMMANDLIST3: Guid = guid(
    0x197d5e15,
    0x4d37,
    0x4d34,
    [0xaf, 0x78, 0x72, 0x4c, 0xd7, 0x0f, 0xdb, 0x1f],
);
pub const IID_ID3D12DEBUGCOMMANDQUEUE: Guid = guid(
    0x09e0bf36,
    0x54ac,
    0x484f,
    [0x88, 0x47, 0x4b, 0xae, 0xea, 0xb6, 0x05, 0x3a],
);
pub const IID_ID3D12DEBUGCOMMANDQUEUE1: Guid = guid(
    0x16be35a2,
    0xbfd6,
    0x49f2,
    [0xbc, 0xae, 0xea, 0xae, 0x4a, 0xff, 0x86, 0x2d],
);
pub const IID_ID3D12INFOQUEUE: Guid = guid(
    0x0742a90b,
    0xc387,
    0x483f,
    [0xb9, 0x46, 0x30, 0xa7, 0xe4, 0xe6, 0x14, 0x58],
);
pub const IID_ID3D12INFOQUEUE1: Guid = guid(
    0x2852dd88,
    0xb484,
    0x4c0c,
    [0xb6, 0xb1, 0x67, 0x16, 0x85, 0x00, 0xe6, 0x00],
);
pub const IID_ID3D12DEVICEREMOVEDEXTENDEDDATA: Guid = guid(
    0x98931d33,
    0x5ae8,
    0x4791,
    [0xaa, 0x3c, 0x1a, 0x73, 0xa2, 0x93, 0x4e, 0x71],
);
pub const IID_ID3D12DEVICEREMOVEDEXTENDEDDATA1: Guid = guid(
    0x9727a022,
    0xcf1d,
    0x4dda,
    [0x9e, 0xba, 0xef, 0xfa, 0x65, 0x3f, 0xc5, 0x06],
);
pub const IID_ID3D12DEVICEREMOVEDEXTENDEDDATA2: Guid = guid(
    0x67fc5816,
    0xe4ca,
    0x4915,
    [0xbf, 0x18, 0x42, 0x54, 0x12, 0x72, 0xda, 0x54],
);
pub const IID_ID3D12DEVICEREMOVEDEXTENDEDDATASETTINGS: Guid = guid(
    0x82bc481c,
    0x6b9b,
    0x4030,
    [0xae, 0xdb, 0x7e, 0xe3, 0xd1, 0xdf, 0x1e, 0x63],
);
pub const IID_ID3D12DEVICEREMOVEDEXTENDEDDATASETTINGS1: Guid = guid(
    0xdbd5ae51,
    0x3317,
    0x4f0a,
    [0xad, 0xf9, 0x1d, 0x7c, 0xed, 0xca, 0xae, 0x0b],
);
pub const IID_ID3D12DEVICEREMOVEDEXTENDEDDATASETTINGS2: Guid = guid(
    0x61552388,
    0x01ab,
    0x4008,
    [0xa4, 0x36, 0x83, 0xdb, 0x18, 0x95, 0x66, 0xea],
);
pub const IID_ID3D12PROTECTEDSESSION: Guid = guid(
    0xa1533d18,
    0x0ac1,
    0x4084,
    [0x85, 0xb9, 0x89, 0xa9, 0x61, 0x16, 0x80, 0x6b],
);
pub const IID_ID3D12PROTECTEDRESOURCESESSION: Guid = guid(
    0x6cd696f4,
    0xf289,
    0x40cc,
    [0x80, 0x91, 0x5a, 0x6c, 0x0a, 0x09, 0x9c, 0x3d],
);
pub const IID_ID3D12PROTECTEDRESOURCESESSION1: Guid = guid(
    0xd6f12dd6,
    0x76fb,
    0x406e,
    [0x89, 0x61, 0x42, 0x96, 0xee, 0xfc, 0x04, 0x09],
);
pub const IID_ID3D12LIFETIMEOWNER: Guid = guid(
    0xe667af9f,
    0xcd56,
    0x4f46,
    [0x83, 0xce, 0x03, 0x2e, 0x59, 0x5d, 0x70, 0xa8],
);
pub const IID_ID3D12LIFETIMETRACKER: Guid = guid(
    0x3fd03d36,
    0x4eb1,
    0x424a,
    [0xa5, 0x82, 0x49, 0x4e, 0xcb, 0x8b, 0xa8, 0x13],
);
pub const IID_ID3D12DEVICEFACTORY: Guid = guid(
    0x61f307d3,
    0xd34e,
    0x4e7c,
    [0x83, 0x74, 0x3b, 0xa4, 0xde, 0x23, 0xcc, 0xcb],
);
pub const IID_ID3D12DEVICECONFIGURATION: Guid = guid(
    0x78dbf87b,
    0xf766,
    0x422b,
    [0xa6, 0x1c, 0xc8, 0xc4, 0x46, 0xbd, 0xb9, 0xad],
);
pub const IID_ID3D12DEVICECONFIGURATION1: Guid = guid(
    0xed342442,
    0x6343,
    0x4e16,
    [0xbb, 0x82, 0xa3, 0xa5, 0x77, 0x87, 0x4e, 0x56],
);
pub const IID_ID3D12SDKCONFIGURATION: Guid = guid(
    0xe9eb5314,
    0x33aa,
    0x42b2,
    [0xa7, 0x18, 0xd7, 0x7f, 0x58, 0xb1, 0xf1, 0xc7],
);
pub const IID_ID3D12SDKCONFIGURATION1: Guid = guid(
    0x8aaf9303,
    0xad25,
    0x48b9,
    [0x9a, 0x57, 0xd9, 0xc3, 0x7e, 0x00, 0x9d, 0x9f],
);
pub const IID_ID3D12TOOLS: Guid = guid(
    0x7071e1f0,
    0xe84b,
    0x4b33,
    [0x97, 0x4f, 0x12, 0xfa, 0x49, 0xde, 0x65, 0xc5],
);
pub const IID_ID3D12TOOLS1: Guid = guid(
    0xe4fbc019,
    0xdd3c,
    0x43e1,
    [0x8f, 0x32, 0x7f, 0x64, 0x95, 0x75, 0xf0, 0xa0],
);
pub const IID_ID3D12TOOLS2: Guid = guid(
    0x01d393c5,
    0xc9b0,
    0x42a1,
    [0x95, 0x8c, 0xc2, 0x6b, 0x02, 0xd4, 0xd0, 0x97],
);
pub const IID_ID3D12DEVICETOOLS: Guid = guid(
    0x2ea68e9c,
    0x19c3,
    0x4e47,
    [0xa1, 0x09, 0x6c, 0xda, 0xdf, 0xf0, 0xac, 0xa9],
);
pub const IID_ID3D12DEVICETOOLS1: Guid = guid(
    0xe30e9fc7,
    0xe641,
    0x4d6e,
    [0x8a, 0x81, 0x9d, 0xd9, 0x20, 0x6e, 0xc4, 0x7a],
);
pub const IID_ID3D12DEVICESTATISTICS: Guid = guid(
    0x3d5ca1a8,
    0xa39e,
    0x4619,
    [0x95, 0xe0, 0xf9, 0xb0, 0xa4, 0x03, 0x40, 0xf5],
);
pub const IID_ID3D12PAGEABLETOOLS: Guid = guid(
    0x8f1359db,
    0xd8d1,
    0x42f9,
    [0xb5, 0xcf, 0x79, 0xf4, 0xcb, 0xad, 0x0d, 0x3d],
);
pub const IID_ID3D12GBVDIAGNOSTICS: Guid = guid(
    0x597985ab,
    0x9b75,
    0x4dbb,
    [0xbe, 0x23, 0x07, 0x61, 0x19, 0x5b, 0xeb, 0xee],
);
pub const IID_ID3D12SHARINGCONTRACT: Guid = guid(
    0x0adf7d52,
    0x929c,
    0x4e61,
    [0xad, 0xdb, 0xff, 0xed, 0x30, 0xde, 0x66, 0xef],
);
pub const IID_ID3D12SWAPCHAINASSISTANT: Guid = guid(
    0xf1df64b6,
    0x57fd,
    0x49cd,
    [0x88, 0x07, 0xc0, 0xeb, 0x88, 0xb4, 0x5c, 0x8f],
);
pub const IID_ID3D12VIRTUALIZATIONGUESTDEVICE: Guid = guid(
    0xbc66d368,
    0x7373,
    0x4943,
    [0x87, 0x57, 0xfc, 0x87, 0xdc, 0x79, 0xe4, 0x76],
);
pub const IID_ID3D12MANUALWRITETRACKINGRESOURCE: Guid = guid(
    0x86ca3b85,
    0x49ad,
    0x4b6e,
    [0xae, 0xd5, 0xed, 0xdb, 0x18, 0x54, 0x0f, 0x41],
);
pub const IID_ID3D12DSRDEVICEFACTORY: Guid = guid(
    0xf343d1a0,
    0xafe3,
    0x439f,
    [0xb1, 0x3d, 0xcd, 0x87, 0xa4, 0x3b, 0x70, 0xca],
);
pub const IID_ID3D12SHADERCACHESESSION: Guid = guid(
    0x28e2495d,
    0x0f64,
    0x4ae4,
    [0xa6, 0xec, 0x12, 0x92, 0x55, 0xdc, 0x49, 0xa8],
);
pub const CLSID_D3D12DEBUG: Guid = guid(
    0xf2352aeb,
    0xdd84,
    0x49fe,
    [0xb9, 0x7b, 0xa9, 0xdc, 0xfd, 0xcc, 0x1b, 0x4f],
);
pub const CLSID_D3D12TOOLS: Guid = guid(
    0xe38216b1,
    0x3c8c,
    0x4833,
    [0xaa, 0x09, 0x0a, 0x06, 0xb6, 0x5d, 0x96, 0xc8],
);
pub const CLSID_D3D12DEVICEREMOVEDEXTENDEDDATA: Guid = guid(
    0x4a75bbc4,
    0x9ff4,
    0x4ad8,
    [0x9f, 0x18, 0xab, 0xae, 0x84, 0xdc, 0x5f, 0xf2],
);
pub const CLSID_D3D12SDKCONFIGURATION: Guid = guid(
    0x7cda6aca,
    0xa03e,
    0x49c8,
    [0x94, 0x58, 0x03, 0x34, 0xd2, 0x0e, 0x07, 0xce],
);
pub const CLSID_D3D12DEVICEFACTORY: Guid = guid(
    0x114863bf,
    0xc386,
    0x4aee,
    [0xb3, 0x9d, 0x8f, 0x0b, 0xbb, 0x06, 0x29, 0x55],
);
pub const CLSID_D3D12DSRDEVICEFACTORY: Guid = guid(
    0xbb6dd27e,
    0x94a9,
    0x41a6,
    [0x9f, 0x1b, 0x13, 0x37, 0x72, 0x17, 0x24, 0x28],
);

/// A process-lifetime dynamic library handle.
pub struct Module(*mut c_void);

impl Module {
    pub fn load(name: &'static [u8]) -> Option<Self> {
        // SAFETY: name is a valid NUL-terminated ANSI DLL name.
        let module = unsafe { LoadLibraryA(name.as_ptr()) };
        (!module.is_null()).then_some(Self(module))
    }

    pub fn proc(&self, name: &'static [u8]) -> Option<*mut c_void> {
        // SAFETY: the module handle is live for the process and name is NUL-terminated.
        let address = unsafe { GetProcAddress(self.0, name.as_ptr()) };
        (!address.is_null()).then_some(address)
    }

    pub fn export<T: Copy>(&self, name: &'static [u8]) -> Option<T> {
        let address = self.proc(name)?;
        assert_eq!(
            size_of::<T>(),
            size_of::<*mut c_void>(),
            "export function pointer has an unexpected ABI size"
        );
        // SAFETY: the caller selects T as this export's documented signature.
        Some(unsafe { transmute_copy(&address) })
    }
}

use std::mem::size_of;

/// Read one method from a COM vtable as its documented function type.
pub unsafe fn vtable<T: Copy>(object: *mut c_void, slot: usize) -> T {
    // SAFETY: the caller supplies a live COM interface and a documented slot.
    let table = unsafe { *(object as *mut *const *const c_void) };
    // SAFETY: the slot is in range and T is that entry's documented signature.
    let address = unsafe { *table.add(slot) };
    assert_eq!(
        size_of::<T>(),
        size_of::<*const c_void>(),
        "vtable function pointer has an unexpected ABI size"
    );
    // SAFETY: the vtable entry has the selected ABI and signature.
    unsafe { transmute_copy::<*const c_void, T>(&address) }
}

/// Owns one COM interface reference.
pub struct ComPtr(pub *mut c_void);

impl ComPtr {
    pub fn null() -> Self {
        Self(ptr::null_mut())
    }

    pub fn as_mut_ptr(&mut self) -> *mut *mut c_void {
        debug_assert!(
            self.0.is_null(),
            "COM output would overwrite a live reference"
        );
        &raw mut self.0
    }

    pub fn is_null(&self) -> bool {
        self.0.is_null()
    }

    pub fn query_interface(&self, iid: &Guid) -> (HResult, ComPtr) {
        query_interface_borrowed(self.0, iid)
    }
}

/// Query a borrowed COM interface without transferring ownership of it.
pub fn query_interface_borrowed(object: *mut c_void, iid: &Guid) -> (HResult, ComPtr) {
    type QueryInterface =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
    let mut result = ComPtr::null();
    if object.is_null() {
        return (0x8000_4002_u32 as HResult, result); // E_NOINTERFACE
    }
    // SAFETY: the caller supplies a live borrowed COM interface; QueryInterface is slot 0.
    let query: QueryInterface = unsafe { vtable(object, 0) };
    // SAFETY: result storage is writable and receives at most one owned reference.
    let hr = unsafe { query(object, iid, result.as_mut_ptr()) };
    (hr, result)
}

impl Drop for ComPtr {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: this is an owned live COM reference; IUnknown::Release is slot 2.
            unsafe {
                let release: unsafe extern "system" fn(*mut c_void) -> u32 = vtable(self.0, 2);
                release(self.0);
            }
        }
    }
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// D3D12_HEAP_PROPERTIES in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapProperties {
    pub type_: i32,
    pub cpu_page_property: i32,
    pub memory_pool_preference: i32,
    pub creation_node_mask: u32,
    pub visible_node_mask: u32,
}

/// D3D12_HEAP_DESC in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapDesc {
    pub size_in_bytes: u64,
    pub properties: HeapProperties,
    pub alignment: u64,
    pub flags: i32,
}

/// DXGI_SAMPLE_DESC embedded in D3D12_RESOURCE_DESC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SampleDesc {
    pub count: u32,
    pub quality: u32,
}

/// D3D12_RESOURCE_DESC in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceDesc {
    pub dimension: i32,
    pub alignment: u64,
    pub width: u64,
    pub height: u32,
    pub depth_or_array_size: u16,
    pub mip_levels: u16,
    pub format: i32,
    pub sample_desc: SampleDesc,
    pub layout: i32,
    pub flags: i32,
}

/// D3D12_COMMAND_QUEUE_DESC in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandQueueDesc {
    pub type_: i32,
    pub priority: i32,
    pub flags: i32,
    pub node_mask: u32,
}

/// D3D12_RANGE in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Range {
    pub begin: usize,
    pub end: usize,
}

/// D3D12_CPU_DESCRIPTOR_HANDLE in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct CpuDescriptorHandle {
    pub ptr: usize,
}

/// D3D12_NODE_ID in d3d12.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeId {
    pub name: *const u16,
    pub array_index: u32,
}

pub fn heap_properties(heap_type: i32) -> HeapProperties {
    HeapProperties {
        type_: heap_type,
        cpu_page_property: 0,
        memory_pool_preference: 0,
        creation_node_mask: 1,
        visible_node_mask: 1,
    }
}

pub fn buffer_desc(width: u64) -> ResourceDesc {
    ResourceDesc {
        dimension: 1, // D3D12_RESOURCE_DIMENSION_BUFFER
        alignment: 0,
        width,
        height: 1,
        depth_or_array_size: 1,
        mip_levels: 1,
        format: 0, // DXGI_FORMAT_UNKNOWN
        sample_desc: SampleDesc {
            count: 1,
            quality: 0,
        },
        layout: 1, // D3D12_TEXTURE_LAYOUT_ROW_MAJOR
        flags: 0,
    }
}

/// Create a feature-level-11.0 device on the WARP adapter.
pub fn create_warp_device() -> Option<ComPtr> {
    let d3d12 = Module::load(b"d3d12.dll\0")?;
    let dxgi = Module::load(b"dxgi.dll\0")?;
    type CreateFactory = unsafe extern "system" fn(*const Guid, *mut *mut c_void) -> HResult;
    type CreateDevice =
        unsafe extern "system" fn(*mut c_void, u32, *const Guid, *mut *mut c_void) -> HResult;
    type EnumWarpAdapter =
        unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> HResult;
    let create_factory: CreateFactory = dxgi.export(b"CreateDXGIFactory1\0")?;
    let create_device: CreateDevice = d3d12.export(b"D3D12CreateDevice\0")?;

    let mut factory = ComPtr::null();
    // SAFETY: the factory IID is valid and output storage is writable.
    let hr = unsafe { create_factory(&IID_DXGI_FACTORY4, factory.as_mut_ptr()) };
    if hr < 0 || factory.is_null() {
        return None;
    }
    // IDXGIFactory4::EnumWarpAdapter is slot 27 in dxgi.h.
    // SAFETY: slot 27 has the documented EnumWarpAdapter signature.
    let enum_warp: EnumWarpAdapter = unsafe { vtable(factory.0, 27) };
    let mut adapter = ComPtr::null();
    // SAFETY: the factory is live and output storage is writable.
    let hr = unsafe { enum_warp(factory.0, &IID_DXGI_ADAPTER, adapter.as_mut_ptr()) };
    if hr < 0 || adapter.is_null() {
        return None;
    }

    let mut device = ComPtr::null();
    // SAFETY: the WARP adapter is live; feature level 11.0 is the broadly supported floor.
    let hr = unsafe { create_device(adapter.0, 0xb000, &IID_ID3D12DEVICE, device.as_mut_ptr()) };
    (hr >= 0 && !device.is_null()).then_some(device)
}

pub fn create_command_queue(device: *mut c_void) -> Option<ComPtr> {
    type CreateCommandQueue = unsafe extern "system" fn(
        *mut c_void,
        *const CommandQueueDesc,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult;
    // SAFETY: device is a live ID3D12Device and slot 8 is CreateCommandQueue.
    let create: CreateCommandQueue = unsafe { vtable(device, 8) };
    let desc = CommandQueueDesc {
        type_: 0,
        priority: 0,
        flags: 0,
        node_mask: 0,
    };
    let mut queue = ComPtr::null();
    // SAFETY: desc is valid and output storage is writable.
    let hr = unsafe { create(device, &desc, &IID_ID3D12COMMANDQUEUE, queue.as_mut_ptr()) };
    (hr >= 0 && !queue.is_null()).then_some(queue)
}

pub fn create_command_allocator(device: *mut c_void) -> Option<ComPtr> {
    type CreateCommandAllocator =
        unsafe extern "system" fn(*mut c_void, i32, *const Guid, *mut *mut c_void) -> HResult;
    // SAFETY: device is a live ID3D12Device and slot 9 is CreateCommandAllocator.
    let create: CreateCommandAllocator = unsafe { vtable(device, 9) };
    let mut allocator = ComPtr::null();
    // SAFETY: zero is D3D12_COMMAND_LIST_TYPE_DIRECT and output storage is writable.
    let hr = unsafe {
        create(
            device,
            0,
            &IID_ID3D12COMMANDALLOCATOR,
            allocator.as_mut_ptr(),
        )
    };
    (hr >= 0 && !allocator.is_null()).then_some(allocator)
}

pub fn create_command_list(device: *mut c_void, allocator: *mut c_void) -> Option<ComPtr> {
    type CreateCommandList = unsafe extern "system" fn(
        *mut c_void,
        u32,
        i32,
        *mut c_void,
        *mut c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult;
    // SAFETY: device is a live ID3D12Device and slot 12 is CreateCommandList.
    let create: CreateCommandList = unsafe { vtable(device, 12) };
    let mut list = ComPtr::null();
    // SAFETY: allocator is a live direct allocator; a null initial pipeline state is valid.
    let hr = unsafe {
        create(
            device,
            0,
            0,
            allocator,
            ptr::null_mut(),
            &IID_ID3D12GRAPHICSCOMMANDLIST,
            list.as_mut_ptr(),
        )
    };
    (hr >= 0 && !list.is_null()).then_some(list)
}

pub fn create_command_list_pair(device: *mut c_void) -> Option<(ComPtr, ComPtr)> {
    let allocator = create_command_allocator(device)?;
    let list = create_command_list(device, allocator.0)?;
    Some((allocator, list))
}

pub fn create_buffer(
    device: *mut c_void,
    heap_type: i32,
    initial_state: i32,
    width: u64,
) -> Option<ComPtr> {
    type CreateCommittedResource = unsafe extern "system" fn(
        *mut c_void,
        *const HeapProperties,
        i32,
        *const ResourceDesc,
        i32,
        *const c_void,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult;
    // SAFETY: device is a live ID3D12Device and slot 27 is CreateCommittedResource.
    let create: CreateCommittedResource = unsafe { vtable(device, 27) };
    let heap = heap_properties(heap_type);
    let desc = buffer_desc(width);
    let mut resource = ComPtr::null();
    // SAFETY: heap and resource descriptors are valid input structures.
    let hr = unsafe {
        create(
            device,
            &heap,
            0,
            &desc,
            initial_state,
            ptr::null(),
            &IID_ID3D12RESOURCE,
            resource.as_mut_ptr(),
        )
    };
    (hr >= 0 && !resource.is_null()).then_some(resource)
}

pub fn create_heap(device: *mut c_void, size: u64) -> Option<ComPtr> {
    type CreateHeap = unsafe extern "system" fn(
        *mut c_void,
        *const HeapDesc,
        *const Guid,
        *mut *mut c_void,
    ) -> HResult;
    // SAFETY: device is a live ID3D12Device and slot 28 is CreateHeap.
    let create: CreateHeap = unsafe { vtable(device, 28) };
    let desc = HeapDesc {
        size_in_bytes: size,
        properties: heap_properties(1),
        alignment: 0,
        flags: 0,
    };
    let mut heap = ComPtr::null();
    // SAFETY: desc is a valid heap descriptor and output storage is writable.
    let hr = unsafe { create(device, &desc, &IID_ID3D12HEAP, heap.as_mut_ptr()) };
    (hr >= 0 && !heap.is_null()).then_some(heap)
}

pub fn create_fence(device: *mut c_void) -> Option<ComPtr> {
    type CreateFence =
        unsafe extern "system" fn(*mut c_void, u64, i32, *const Guid, *mut *mut c_void) -> HResult;
    // SAFETY: device is a live ID3D12Device and slot 36 is CreateFence.
    let create: CreateFence = unsafe { vtable(device, 36) };
    let mut fence = ComPtr::null();
    // SAFETY: zero initial value and no flags are valid; output storage is writable.
    let hr = unsafe { create(device, 0, 0, &IID_ID3D12FENCE, fence.as_mut_ptr()) };
    (hr >= 0 && !fence.is_null()).then_some(fence)
}
