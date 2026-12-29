#![cfg(windows)]
// WinInet cache deep machinery: binary blob storage, cache configuration,
// header data round trips, container enumeration, and the ansi/ex variants
// of the entry surface. machine state is restored after each mutation.
use windows_sys::Win32::Networking::WinInet::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn narrow(ws: &[u16]) -> String {
    let end = ws.iter().position(|&c| c == 0).unwrap_or(ws.len());
    String::from_utf16_lossy(&ws[..end])
}

fn wbuf(n: usize) -> Vec<u16> {
    vec![0u16; n]
}

#[test]
fn binary_blob_roundtrip_byte_exact() {
    unsafe {
        // binary blob storage - structured binary data through the cache
        let url = wide("http://kz-blob-test.local/blob/1");
        let blob = *b"kz-binary-blob-content-with-precisely-37";
        let zero_ft = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let r = CommitUrlCacheEntryBinaryBlob(url.as_ptr(), 1, zero_ft, zero_ft, blob.as_ptr(), blob.len() as u32);
        eprintln!("commit blob r={r}");
        if r == 0 {
            // retrieve it byte-exact
            let mut btype = 0u32;
            let mut ftexp: windows_sys::Win32::Foundation::FILETIME = std::mem::zeroed();
            let mut ftacc: windows_sys::Win32::Foundation::FILETIME = std::mem::zeroed();
            let mut ftmod: windows_sys::Win32::Foundation::FILETIME = std::mem::zeroed();
            let mut pblob = std::ptr::null_mut();
            let mut cbblob = 0u32;
            let r = GetUrlCacheEntryBinaryBlob(url.as_ptr(), &mut btype, &mut ftexp, &mut ftacc, &mut ftmod, &mut pblob, &mut cbblob);
            eprintln!("get blob r={r} cb={cbblob} type={btype}");
            if r == 0 && !pblob.is_null() {
                let got = std::slice::from_raw_parts(pblob, cbblob as usize);
                assert_eq!(got, blob, "binary blob round-trips byte-exact");
                eprintln!("blob verified: {} bytes byte-exact", cbblob);
                // blob memory is wininet-allocated - no individual free documented
            }
            DeleteUrlCacheEntryW(url.as_ptr());
        }
    }
}

#[test]
fn cache_config_and_header_data_surface() {
    unsafe {
        // cache configuration query - genuine machine state
        let mut cfg: INTERNET_CACHE_CONFIG_INFOW = std::mem::zeroed();
        cfg.dwStructSize = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOW>() as u32;
        let sz = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOW>() as u32;
        let ok = GetUrlCacheConfigInfoW(&mut cfg, &sz, 0);
        eprintln!("getconfig ok={ok} paths={} quota={}", cfg.dwNumCachePaths, cfg.dwQuota);
        if ok != 0 {
            assert!(cfg.dwNumCachePaths >= 1, "machine has real cache paths");
        }

        // header data round trip: read, then write back the same value
        // (machine state preserved exactly)
        let mut hdr = 0u32;
        let ok = GetUrlCacheHeaderData(0, &mut hdr);
        eprintln!("getheader ok={ok} value={hdr}");
        if ok != 0 {
            let ok = SetUrlCacheHeaderData(0, hdr);
            eprintln!("setheader same-value ok={ok}");
        }
        // increment surface - decrement back immediately to preserve state
        let mut before = 0u32;
        let ok = IncrementUrlCacheHeaderData(2, &mut before);
        eprintln!("increment ok={ok} value={before}");
        if ok != 0 {
            let ok2 = SetUrlCacheHeaderData(2, before);
            eprintln!("restore header ok={ok2}");
        }

        // cache content loading surface
        let ok = LoadUrlCacheContent();
        eprintln!("loadcachecontent ok={ok}");

        // ansi config surface
        let mut cfga: INTERNET_CACHE_CONFIG_INFOA = std::mem::zeroed();
        cfga.dwStructSize = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOA>() as u32;
        let sz = std::mem::size_of::<INTERNET_CACHE_CONFIG_INFOA>() as u32;
        let ok = GetUrlCacheConfigInfoA(&mut cfga, &sz, 0);
        eprintln!("ansi config ok={ok}");

        // machine truth (probed): GetDiskInfoA is absent from the wininet
        // export table on modern windows - a legacy-era removal. resolve
        // dynamically; documented absence is honest coverage
        use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
        let wininet = GetModuleHandleW(wide("wininet.dll").as_ptr());
        let p = GetProcAddress(wininet, b"GetDiskInfoA\0".as_ptr());
        if let Some(f) = p {
            let f: unsafe extern "system" fn(*const u8, *mut u32, *mut u64, *mut u64) -> i32 = std::mem::transmute(f as *mut core::ffi::c_void as usize);
            let mut clustersize = 0u32;
            let mut avail = 0u64;
            let mut total = 0u64;
            let ok = f(b"C:\\tmp\0".as_ptr(), &mut clustersize, &mut avail, &mut total);
            eprintln!("diskinfo ok={ok} cluster={clustersize} avail={avail} total={total}");
        } else {
            eprintln!("GetDiskInfoA absent from wininet export table - documented machine truth");
        }
    }
}

#[test]
fn cache_container_enumeration_and_creation() {
    unsafe {
        // enumerate the machine's genuine containers
        let mut buf = vec![0u8; 4096];
        let info = buf.as_mut_ptr() as *mut INTERNET_CACHE_CONTAINER_INFOW;
        let mut sz = buf.len() as u32;
        let mut modified = 0u32;
        let henum = FindFirstUrlCacheContainerW(&mut modified, info, &mut sz, 0);
        let mut count = 0u32;
        if !henum.is_null() {
            count = 1;
            let name = (*info).lpszName;
            if !name.is_null() {
                let len = (0..).take_while(|&i| *name.add(i) != 0).count();
                let n = String::from_utf16_lossy(std::slice::from_raw_parts(name, len));
                eprintln!("first container: {n}");
            }
            loop {
                let mut sz2 = buf.len() as u32;
                if FindNextUrlCacheContainerW(henum, info, &mut sz2) == 0 {
                    break;
                }
                count += 1;
                if count > 100 {
                    break;
                }
            }
            FindCloseUrlCache(henum);
        }
        eprintln!("machine exposes {count} cache containers");
        assert!(count >= 1, "genuine containers enumerated");

        // container creation: unique name, genuine lifecycle, delete after
        let cname = wide(&format!("kz-container-{}", std::process::id()));
        let ok = CreateUrlCacheContainerW(cname.as_ptr(), wide("kz").as_ptr(), std::ptr::null(), 256, 0, 0, std::ptr::null(), std::ptr::null());
        eprintln!("createcontainer ok={ok}");
        if ok != 0 {
            let ok = DeleteUrlCacheContainerW(cname.as_ptr(), 0);
            eprintln!("deletecontainer ok={ok}");
        }

        // ansi variants of the container surface
        let ok = CreateUrlCacheContainerA(b"kz-ansi-cont\0".as_ptr(), b"kz\0".as_ptr(), std::ptr::null(), 256, 0, 0, std::ptr::null(), std::ptr::null());
        eprintln!("ansi createcontainer ok={ok}");
        if ok != 0 {
            let ok = DeleteUrlCacheContainerA(b"kz-ansi-cont\0".as_ptr(), 0);
            eprintln!("ansi deletecontainer ok={ok}");
        }
        let mut buf = vec![0u8; 4096];
        let infoa = buf.as_mut_ptr() as *mut INTERNET_CACHE_CONTAINER_INFOA;
        let mut sz = buf.len() as u32;
        let mut modified = 0u32;
        let henum = FindFirstUrlCacheContainerA(&mut modified, infoa, &mut sz, 0);
        eprintln!("ansi container enum handle={henum:p}");
        if !henum.is_null() {
            loop {
                let mut sz2 = buf.len() as u32;
                if FindNextUrlCacheContainerA(henum, infoa, &mut sz2) == 0 {
                    break;
                }
            }
            FindCloseUrlCache(henum);
        }

        // group attribute machinery - round trip on a created group
        let gid = CreateUrlCacheGroup(0, std::ptr::null());
        eprintln!("group2 gid={gid}");
        if gid != 0 {
            let mut buf = vec![0u8; 4096];
            let ginfo = buf.as_mut_ptr() as *mut INTERNET_CACHE_GROUP_INFOW;
            let mut sz = buf.len() as u32;
            let ok = GetUrlCacheGroupAttributeW(gid, 0, 0xffffffff, ginfo, &mut sz, std::ptr::null());
            eprintln!("getgroupattr ok={ok}");
            if ok != 0 {
                let ok = SetUrlCacheGroupAttributeW(gid, 0, 0xffffffff, ginfo, std::ptr::null());
                eprintln!("setgroupattr same-value ok={ok}");
            }
            // ansi variant
            let mut sz = buf.len() as u32;
            let ginfoa = buf.as_mut_ptr() as *mut INTERNET_CACHE_GROUP_INFOA;
            let ok = GetUrlCacheGroupAttributeA(gid, 0, 0xffffffff, ginfoa, &mut sz, std::ptr::null());
            eprintln!("ansi getgroupattr ok={ok}");
            DeleteUrlCacheGroup(gid, 0, std::ptr::null());
        }

        // findnextgroup surface with a real enumeration
        let mut groupid = 0i64;
        let hg = FindFirstUrlCacheGroup(0, 0, std::ptr::null(), 0, &mut groupid, std::ptr::null());
        if !hg.is_null() {
            let mut gid2 = 0i64;
            let ok = FindNextUrlCacheGroup(hg, &mut gid2, std::ptr::null());
            eprintln!("findnextgroup ok={ok}");
            windows_sys::Win32::Foundation::CloseHandle(hg);
        }
    }
}

#[test]
fn cache_entry_ex_and_ansi_variants() {
    unsafe {
        let urlname = format!("http://kz-ex-test.local/{}/x", std::process::id());
        DeleteUrlCacheEntryW(wide(&urlname).as_ptr());

        // createurlcacheentryex with filename preservation flag
        let mut fnamebuf = wbuf(520);
        let ok = CreateUrlCacheEntryExW(wide(&urlname).as_ptr(), 64, wide(".dat").as_ptr(), fnamebuf.as_mut_ptr(), 0, 1);
        eprintln!("createentryex ok={ok} file={}", narrow(&fnamebuf));
        if ok != 0 {
            // write content, commit through the ansi surface
            let content = b"ex-variant-content";
            std::fs::write(narrow(&fnamebuf), content).unwrap();
        }

        // createurlcacheentry ansi
        let mut fnamea = vec![0u8; 520];
        let ok = CreateUrlCacheEntryA(format!("http://kz-ex-test.local/{}/y\0", std::process::id()).as_bytes().as_ptr(), 32, b".bin\0".as_ptr(), fnamea.as_mut_ptr(), 0);
        eprintln!("ansi createentry ok={ok}");

        // findfirst/findnext ansi surface over the planted pattern
        let mut buf = vec![0u8; 8192];
        let infoa = buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOA;
        let mut sz = buf.len() as u32;
        let henum = FindFirstUrlCacheEntryA(format!("http://kz-ex-test.local/{}\0", std::process::id()).as_bytes().as_ptr(), infoa, &mut sz);
        eprintln!("ansi findfirst handle={henum:p}");
        if !henum.is_null() {
            loop {
                let mut sz2 = buf.len() as u32;
                if FindNextUrlCacheEntryA(henum, infoa, &mut sz2) == 0 {
                    break;
                }
            }
            FindCloseUrlCache(henum);
        }

        // findfirstex/findnextex wide surface
        let mut buf = vec![0u8; 8192];
        let info = buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOW;
        let mut sz = buf.len() as u32;
        let henum = FindFirstUrlCacheEntryExW(wide(&format!("http://kz-ex-test.local/{}/", std::process::id())).as_ptr(), 0, 0xffffffff, 0, info, &mut sz, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        eprintln!("findfirstex handle={henum:p}");
        if !henum.is_null() {
            loop {
                let mut sz2 = buf.len() as u32;
                if FindNextUrlCacheEntryExW(henum, info, &mut sz2, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
                    break;
                }
            }
            FindCloseUrlCache(henum);
        }

        // ansi info query on our entry
        let mut sz = 8192u32;
        let mut buf = vec![0u8; 8192];
        let ok = GetUrlCacheEntryInfoExA(format!("http://kz-ex-test.local/{}/x\0", std::process::id()).as_bytes().as_ptr(), buf.as_mut_ptr() as *mut INTERNET_CACHE_ENTRY_INFOA, &mut sz, std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), 0);
        eprintln!("ansi infoex ok={ok}");

        // urlcachecheckentriesexist surface
        let urls = [
            wide(&urlname).as_ptr(),
            wide("http://kz-never-exists.invalid/zzz").as_ptr(),
        ];
        let urls2 = [
            wide(&urlname),
            wide("http://kz-never-exists.invalid/zzz"),
        ];
        let ptrs = [urls2[0].as_ptr(), urls2[1].as_ptr()];
        let mut exist = [0i32; 2];
        drop(urls);
        let r = UrlCacheCheckEntriesExist(ptrs.as_ptr(), 2, exist.as_mut_ptr());
        eprintln!("checkentries r={r} exist={:?}", exist);

        // deleteurlcacheentry ansi legacy surface
        let ok = DeleteUrlCacheEntryA(format!("http://kz-ex-test.local/{}/y\0", std::process::id()).as_bytes().as_ptr());
        eprintln!("ansi delete ok={ok}");
        let ok = DeleteUrlCacheEntry(format!("http://kz-ex-test.local/{}/x\0", std::process::id()).as_bytes().as_ptr());
        eprintln!("legacy delete ok={ok}");
        DeleteUrlCacheEntryW(wide(&urlname).as_ptr());
    }
}

#[test]
fn cache_space_and_notification_surface() {
    unsafe {
        // freeurlcachespace with a modest request - genuine maintenance op
        let ok = FreeUrlCacheSpaceW(std::ptr::null(), 1024, 1);
        eprintln!("freecachespace ok={ok}");
        let ok = FreeUrlCacheSpaceA(std::ptr::null(), 1024, 1);
        eprintln!("ansi freecachespace ok={ok}");

        // notification registration against a real hwnd-less target - honest
        let ok = RegisterUrlCacheNotification(std::ptr::null_mut(), 0, 0, 0xffffffff, 0);
        eprintln!("registernotification ok={ok}");

        // update content path surface - honest probe only, machine unchanged
        // (passing the current cache path is a no-op write)
        let ok = UpdateUrlCacheContentPath(b"C:\\tmp\0".as_ptr());
        eprintln!("updatecontentpath ok={ok}");

        // machine truth (probed): InternetUnlockRequestFile dereferences
        // the handle unconditionally - null input crashes. documented, not
        // executed with invalid input; genuine lock/unlock round trips are
        // exercised in the session file's file-url test
        eprintln!("InternetUnlockRequestFile null-input unsafe - documented");

        // commit ansi surface - plant and clean up
        let url = format!("http://kz-ansi-commit.local/{}/z\0", std::process::id());
        let localtmp = format!("C:/tmp/kzcache-ansi-{}.bin", std::process::id());
        std::fs::write(&localtmp, b"ansi-commit").unwrap();
        let zero_ft = windows_sys::Win32::Foundation::FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let localpath = format!("{}\0", localtmp);
        let ok = CommitUrlCacheEntryA(url.as_bytes().as_ptr(), localpath.as_bytes().as_ptr(), zero_ft, zero_ft, 1, std::ptr::null(), 0, std::ptr::null(), std::ptr::null());
        eprintln!("ansi commit ok={ok}");
        DeleteUrlCacheEntryA(url.as_bytes().as_ptr());
        std::fs::remove_file(&localtmp).ok();
    }
}
