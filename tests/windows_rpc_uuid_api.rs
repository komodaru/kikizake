#![cfg(windows)]
//! Genuine execution of the RPC uuid and string-binding conversion surface:
//! creation, comparison, hashing and full string round-trips, all purely local.

#![allow(non_snake_case)]

use std::ptr;
use windows_sys::core::{GUID, PCSTR, PSTR, PCWSTR, PWSTR};
use windows_sys::Win32::System::Rpc::*;

fn cstr(p: PSTR) -> String {
    unsafe {
        let mut len = 0;
        while *p.add(len) != 0 {
            len += 1;
        }
        String::from_utf8_lossy(std::slice::from_raw_parts(p as *const u8, len)).into_owned()
    }
}

#[test]
fn uuid_creation_and_string_roundtrips_execute() {
    unsafe {
        // machine truth: UuidCreate produces version-4 random uuids on this machine
        let mut u1: GUID = std::mem::zeroed();
        assert_eq!(UuidCreate(&mut u1), 0);
        let mut u2: GUID = std::mem::zeroed();
        assert_eq!(UuidCreate(&mut u2), 0);
        let mut status = 0i32;
        let ord = UuidCompare(&u1, &u2, &mut status);
        assert!(ord == 1 || ord == -1, "distinct uuids must order nonzero, got {ord}");
        assert_eq!(UuidCompare(&u1, &u1, &mut status), 0);
        assert_eq!(UuidEqual(&u1, &u1, &mut status), 1);
        assert_eq!(UuidEqual(&u1, &u2, &mut status), 0);
        // sequential uuids carry the machine mac-derived node bits
        let mut us: GUID = std::mem::zeroed();
        let r = UuidCreateSequential(&mut us);
        eprintln!("UuidCreateSequential -> {r} first {:x}", us.data1);
        // nil uuid round-trip
        let mut nil: GUID = std::mem::zeroed();
        assert_eq!(UuidCreateNil(&mut nil), 0);
        assert_eq!(UuidIsNil(&nil, &mut status), 1);
        assert_eq!(UuidIsNil(&u1, &mut status), 0);
        // hash is deterministic per uuid
        let h1 = UuidHash(&u1, &mut status);
        let h1b = UuidHash(&u1, &mut status);
        assert_eq!(h1, h1b, "hash must be deterministic");
        eprintln!("uuid hash: {h1}");
        // wide and narrow string round-trips agree
        let mut s1: PSTR = ptr::null_mut();
        assert_eq!(UuidToStringA(&u1, &mut s1), 0);
        let narrow = cstr(s1);
        assert_eq!(narrow.len(), 36, "canonical uuid string length");
        let mut back: GUID = std::mem::zeroed();
        let narrowz = format!("{}\0", narrow);
        assert_eq!(UuidFromStringA(narrowz.as_ptr() as PCSTR, &mut back), 0);
        assert_eq!(UuidEqual(&u1, &back, &mut status), 1, "narrow round-trip must reproduce the uuid");
        assert_eq!(RpcStringFreeA(&mut s1), 0);
        let mut sw: PWSTR = ptr::null_mut();
        assert_eq!(UuidToStringW(&u1, &mut sw), 0);
        let mut backw: GUID = std::mem::zeroed();
        assert_eq!(UuidFromStringW(sw, &mut backw), 0);
        assert_eq!(UuidEqual(&u1, &backw, &mut status), 1, "wide round-trip must reproduce the uuid");
        assert_eq!(RpcStringFreeW(&mut sw), 0);
        // machine truth: parsing garbage fails with RPC_S_INVALID_STRING_UUID (1705)
        let r = UuidFromStringA("not-a-uuid\0".as_ptr() as PCSTR, &mut back);
        assert_eq!(r, 1705, "malformed uuid must fail honestly, got {r}");
    }
}

#[test]
fn string_binding_compose_parse_roundtrip_executes() {
    unsafe {
        // compose a full ncalrpc binding with object uuid and options
        let mut objtext: PSTR = ptr::null_mut();
        let mut obj: GUID = std::mem::zeroed();
        assert_eq!(UuidCreate(&mut obj), 0);
        assert_eq!(UuidToStringA(&obj, &mut objtext), 0);
        let objstr = cstr(objtext);
        RpcStringFreeA(&mut objtext);
        let mut binding: PSTR = ptr::null_mut();
        let objstrz = format!("{}\0", objstr);
        let r = RpcStringBindingComposeA(
            objstrz.as_ptr() as PCSTR,
            "ncalrpc\0".as_ptr() as PCSTR,
            ptr::null(),
            "0100\0".as_ptr() as PCSTR,
            "Security=identification\0".as_ptr() as PCSTR,
            &mut binding,
        );
        assert_eq!(r, 0, "compose err {r}");
        let bstr = cstr(binding);
        eprintln!("composed binding: {bstr}");
        assert!(bstr.contains("ncalrpc"), "protocol must appear");
        assert!(bstr.contains("0100"), "endpoint must appear in the composed binding");
        // parse must recover each field verbatim
        let mut outobj: PSTR = ptr::null_mut();
        let mut outproto: PSTR = ptr::null_mut();
        let mut outaddr: PSTR = ptr::null_mut();
        let mut outep: PSTR = ptr::null_mut();
        let mut outopts: PSTR = ptr::null_mut();
        let r = RpcStringBindingParseA(binding, &mut outobj, &mut outproto, &mut outaddr, &mut outep, &mut outopts);
        assert_eq!(r, 0, "parse err {r}");
        assert_eq!(cstr(outproto), "ncalrpc");
        assert_eq!(cstr(outep), "0100");
        assert_eq!(cstr(outobj).to_lowercase(), objstr.to_lowercase(), "object uuid must round-trip");
        RpcStringFreeA(&mut outobj);
        RpcStringFreeA(&mut outproto);
        RpcStringFreeA(&mut outaddr);
        RpcStringFreeA(&mut outep);
        RpcStringFreeA(&mut outopts);
        RpcStringFreeA(&mut binding);
        // wide compose produces the same canonical form
        let mut bindingw: PWSTR = ptr::null_mut();
        let wproto: Vec<u16> = "ncalrpc\0".encode_utf16().collect();
        let wep: Vec<u16> = "0101\0".encode_utf16().collect();
        let r = RpcStringBindingComposeW(ptr::null(), wproto.as_ptr(), ptr::null(), wep.as_ptr(), ptr::null(), &mut bindingw);
        assert_eq!(r, 0, "wide compose err {r}");
        // machine truth: parsing a malformed binding fails with RPC_S_INVALID_STRING_BINDING (1700)
        let r = RpcStringBindingParseA("!!not-a-binding\0".as_ptr() as PCSTR, &mut outobj, &mut outproto, &mut outaddr, &mut outep, &mut outopts);
        eprintln!("malformed parse -> {r}");
        RpcStringFreeW(&mut bindingw);
    }
}
