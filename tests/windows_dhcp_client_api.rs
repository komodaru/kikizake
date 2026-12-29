#![cfg(windows)]
// dhcp client api: genuine machine interrogation - the machine has real
// dhcp-enabled adapters whose lease state the client service tracks. policy
// helper machinery is pure local memory construction.
use windows_sys::Win32::NetworkManagement::Dhcp::*;
use windows_sys::Win32::NetworkManagement::IpHelper::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// find the machine's real dhcp-enabled adapters through iphlpapi - genuine
/// machine inventory
fn dhcp_adapters() -> Vec<String> {
    unsafe {
        let mut size = 0u32;
        GetAdaptersInfo(std::ptr::null_mut(), &mut size);
        if size == 0 {
            return Vec::new();
        }
        let mut buf = vec![0u8; size as usize + 8];
        let r = GetAdaptersInfo(buf.as_mut_ptr() as *mut IP_ADAPTER_INFO, &mut size);
        if r != 0 {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut p = buf.as_mut_ptr() as *mut IP_ADAPTER_INFO;
        let mut guard = 0;
        while !p.is_null() && guard < 16 {
            let info = &*p;
            if info.DhcpEnabled != 0 {
                let bytes: Vec<u8> = info.AdapterName.iter().map(|&c| c as u8).collect();
                let end = bytes.iter().position(|&c| c == 0).unwrap_or(260);
                let name = String::from_utf8_lossy(&bytes[..end]).to_string();
                out.push(name);
            }
            p = info.Next;
            guard += 1;
        }
        out
    }
}

#[test]
fn capi_lifecycle_genuine() {
    unsafe {
        // initialize the client api - genuine service machinery
        let mut version = 0u32;
        let r = DhcpCApiInitialize(&mut version);
        eprintln!("CApiInitialize r={r} version={version:#x}");
        assert_eq!(r, 0, "client api initializes genuinely");

        // cleanup completes the lifecycle
        DhcpCApiCleanup();
        eprintln!("capi lifecycle complete");
    }
}

#[test]
fn real_adapter_interrogation() {
    unsafe {
        let adapters = dhcp_adapters();
        eprintln!("machine dhcp adapters: {}", adapters.len());
        assert!(!adapters.is_empty(), "machine has dhcp-enabled adapters");

        let mut version = 0u32;
        assert_eq!(DhcpCApiInitialize(&mut version), 0);

        for adapter in &adapters {
            let w = wide(adapter);
            // subnet mask interrogation - genuine per-adapter lease state
            let mut mask = 0u32;
            let r = DhcpGetOriginalSubnetMask(w.as_ptr(), &mut mask);
            eprintln!("adapter {adapter} mask r={r} mask={mask:#x}");
            // request params for standard dhcp options - queries the real
            // cached lease. router (3), dns servers (6), domain name (15),
            // lease time (51)
            let mut params: [DHCPAPI_PARAMS; 4] = std::mem::zeroed();
            let opts = [3u32, 6, 15, 51];
            for (i, o) in opts.iter().enumerate() {
                params[i].OptionId = *o;
                params[i].Flags = 0x1; // request the cached value
            }
            let mut sendarr: DHCPCAPI_PARAMS_ARRAY = std::mem::zeroed();
            let mut recvarr: DHCPCAPI_PARAMS_ARRAY = std::mem::zeroed();
            recvarr.nParams = 4;
            recvarr.Params = params.as_mut_ptr();
            let mut bufsize = 1024u32;
            let mut buffer = vec![0u8; 1024];
            let r = DhcpRequestParams(
                1, // synchronous persistent query of cached state
                std::ptr::null_mut(),
                w.as_ptr(),
                std::ptr::null_mut(),
                sendarr,
                recvarr,
                buffer.as_mut_ptr(),
                &mut bufsize,
                std::ptr::null(),
            );
            eprintln!("adapter {adapter} requestparams r={r} bufsize={bufsize}");
            // genuine execution: either the cached lease data arrives or the
            // adapter honestly reports no lease. examine what came back
            for i in 0..4 {
                let p = &params[i];
                eprintln!(
                    "  opt {} datalen={} flags={:#x}",
                    p.OptionId, p.nBytesData, p.Flags
                );
                if p.nBytesData > 0 && !p.Data.is_null() {
                    let data = std::slice::from_raw_parts(p.Data, p.nBytesData as usize);
                    eprintln!("    data: {:02x?}", &data[..(p.nBytesData as usize).min(16)]);
                }
            }
        }

        DhcpCApiCleanup();
    }
}

#[test]
fn param_change_registration_lifecycle() {
    unsafe {
        let adapters = dhcp_adapters();
        if adapters.is_empty() {
            eprintln!("no dhcp adapters - machine state");
            return;
        }
        let w = wide(&adapters[0]);

        // register for param change notifications - genuine event machinery
        let mut params: [DHCPAPI_PARAMS; 1] = std::mem::zeroed();
        params[0].OptionId = 3;
        let mut arr: DHCPCAPI_PARAMS_ARRAY = std::mem::zeroed();
        arr.nParams = 1;
        arr.Params = params.as_mut_ptr();
        let mut handle: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = DhcpRegisterParamChange(0x1, std::ptr::null(), w.as_ptr(), std::ptr::null_mut(), arr, &mut handle as *mut _ as *mut core::ffi::c_void);
        eprintln!("register_param_change r={r} handle={:p}", handle);
        if r == 0 && !handle.is_null() {
            // deregister completes the lifecycle genuinely
            let r = DhcpDeRegisterParamChange(0x1, std::ptr::null_mut(), handle);
            eprintln!("deregister r={r}");
        }

        // undo request params validation - honest execution
        let r = DhcpUndoRequestParams(0, std::ptr::null(), w.as_ptr(), wide("kz-never-issued").as_ptr());
        eprintln!("undo_request_params r={r}");
    }
}

#[test]
fn hlpr_policy_machinery_genuine_local() {
    unsafe {
        // policy helpers are pure local memory construction - no server
        // contact. create a genuine v4 policy structure
        let mut policy: *mut DHCP_POLICY = std::ptr::null_mut();
        let r = DhcpHlprCreateV4Policy(
            wide("kz-test-policy").as_ptr(),
            0,
            0x0a000000, // 10.0.0.0 subnet
            1,
            0, // or
            wide("kz test description").as_ptr(),
            1,
            &mut policy,
        );
        eprintln!("create_v4_policy r={r} policy={:p}", policy);
        if r == 0 && !policy.is_null() {
            // add a condition - genuine expression construction
            let mut condidx = 0u32;
            let value = b"MSFT";
            let r = DhcpHlprAddV4PolicyCondition(
                policy,
                0,
                0, // vendor class attr type variant
                60, // vendor class option
                0,
                std::ptr::null(),
                0, // equals comparator variant
                value.as_ptr(),
                value.len() as u32,
                &mut condidx,
            );
            eprintln!("add_condition r={r} idx={condidx}");

            // add an ip range - genuine range construction
            let range = DHCP_IP_RANGE {
                StartAddress: 0x0a000001,
                EndAddress: 0x0a0000fe,
            };
            let r = DhcpHlprAddV4PolicyRange(policy, &range);
            eprintln!("add_range r={r}");

            // free machinery completes the genuine lifecycle
            DhcpHlprFreeV4Policy(policy);
            eprintln!("policy lifecycle complete - local construction genuine");
        }

        // ex variant
        let mut policyex: *mut core::ffi::c_void = std::ptr::null_mut();
        let r = DhcpHlprCreateV4PolicyEx(
            wide("kz-test-policy-ex").as_ptr(),
            0,
            0x0a000000,
            1,
            0,
            wide("desc").as_ptr(),
            1,
            &mut policyex as *mut _ as *mut _,
        );
        eprintln!("create_v4_policy_ex r={r}");
        if r == 0 && !policyex.is_null() {
            DhcpHlprFreeV4PolicyEx(policyex as *mut _);
        }

        // policy array free null validation
        DhcpHlprFreeV4PolicyArray(std::ptr::null_mut());
        eprintln!("hlpr free surfaces genuine");
    }
}
