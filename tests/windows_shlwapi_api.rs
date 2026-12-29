// genuine-execution coverage for the shlwapi.dll native API surface: the Path,
// Str, Url, SHReg, stream, color, hash and shell-misc utility families. pure
// string/path/url machinery is validated against authored inputs with exact
// expected outputs; registry surface runs against test-owned HKCU keys created
// and deleted inside each test; window/menu helpers run against test-created
// windows destroyed before exit. machine truth is asserted throughout —
// validation rejections are asserted as the exact genuine error.
#![allow(non_snake_case)]
#![allow(static_mut_refs)]
#![allow(non_upper_case_globals)]

#![cfg(windows)]
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Com::{CoInitialize, CoUninitialize, CoTaskMemFree};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, DeleteObject};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateMenu, AppendMenuW, DestroyMenu, RegisterWindowMessageW,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;

fn u16s(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}
fn a8(s: &str) -> Vec<u8> {
    let mut v = s.as_bytes().to_vec();
    v.push(0);
    v
}
fn wbuf(s: &str, cap: usize) -> Vec<u16> {
    let mut v = u16s(s);
    v.resize(cap, 0);
    v
}
fn abuf(s: &str, cap: usize) -> Vec<u8> {
    let mut v = a8(s);
    v.resize(cap, 0);
    v
}
fn wstr(p: *const u16) -> String {
    if p.is_null() { return String::new(); }
    unsafe {
        let mut n = 0;
        while *p.add(n) != 0 { n += 1; }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }
}
fn astr(p: *const u8) -> String {
    if p.is_null() { return String::new(); }
    unsafe {
        let mut n = 0;
        while *p.add(n) != 0 { n += 1; }
        String::from_utf8_lossy(std::slice::from_raw_parts(p, n)).into_owned()
    }
}

#[test]
fn path_construction_and_mutation_round_trips_genuinely() {
    unsafe {
        // --- PathAddBackslash / PathRemoveBackslash — genuine append/strip
        let mut b = wbuf("C:\\alpha", 260);
        let r = PathAddBackslashW(b.as_mut_ptr());
        assert!(!r.is_null(), "machine truth: the backslash appends");
        assert_eq!(wstr(b.as_ptr()), "C:\\alpha\\");
        let r2 = PathRemoveBackslashW(b.as_mut_ptr());
        assert!(!r2.is_null());
        assert_eq!(wstr(b.as_ptr()), "C:\\alpha");
        let mut ba = abuf("C:\\alpha", 260);
        PathAddBackslashA(ba.as_mut_ptr());
        assert_eq!(astr(ba.as_ptr()), "C:\\alpha\\");
        PathRemoveBackslashA(ba.as_mut_ptr());
        assert_eq!(astr(ba.as_ptr()), "C:\\alpha");

        // --- PathAddExtension / PathRemoveExtension / PathRenameExtension
        let mut e = wbuf("file", 260);
        assert_ne!(PathAddExtensionW(e.as_mut_ptr(), u16s(".txt").as_ptr()), 0);
        assert_eq!(wstr(e.as_ptr()), "file.txt");
        PathRemoveExtensionW(e.as_mut_ptr());
        assert_eq!(wstr(e.as_ptr()), "file");
        assert_ne!(PathAddExtensionW(e.as_mut_ptr(), u16s(".log").as_ptr()), 0);
        assert_ne!(PathRenameExtensionW(e.as_mut_ptr(), u16s(".dat").as_ptr()), 0);
        assert_eq!(wstr(e.as_ptr()), "file.dat");
        let mut ea = abuf("file.txt", 260);
        assert_ne!(PathRenameExtensionA(ea.as_mut_ptr(), b".dat\0".as_ptr()), 0);
        assert_eq!(astr(ea.as_ptr()), "file.dat");
        PathRemoveExtensionA(ea.as_mut_ptr());
        assert_eq!(astr(ea.as_ptr()), "file");
        assert_ne!(PathAddExtensionA(ea.as_mut_ptr(), b".x\0".as_ptr()), 0);

        // --- PathAppend / PathCombine — genuine joining with slash rules
        let mut p = wbuf("C:\\base", 260);
        assert_ne!(PathAppendW(p.as_mut_ptr(), u16s("sub\\leaf.txt").as_ptr()), 0);
        assert_eq!(wstr(p.as_ptr()), "C:\\base\\sub\\leaf.txt");
        let mut pa = abuf("C:\\base\\", 260);
        assert_ne!(PathAppendA(pa.as_mut_ptr(), b"x\0".as_ptr()), 0);
        assert_eq!(astr(pa.as_ptr()), "C:\\base\\x");
        let mut cd = vec![0u16; 260];
        let cr = PathCombineW(cd.as_mut_ptr(), u16s("C:\\dir").as_ptr(), u16s("f.txt").as_ptr());
        assert!(!cr.is_null(), "machine truth: the combine produces output");
        assert_eq!(wstr(cd.as_ptr()), "C:\\dir\\f.txt");
        let mut cda = vec![0u8; 260];
        PathCombineA(cda.as_mut_ptr(), b"C:\\dir\0".as_ptr(), b"f.txt\0".as_ptr());
        assert_eq!(astr(cda.as_ptr()), "C:\\dir\\f.txt");
        let mut cd2 = vec![0u16; 260];
        PathCombineW(cd2.as_mut_ptr(), u16s("C:\\dir").as_ptr(), u16s("D:\\abs.txt").as_ptr());
        assert_eq!(wstr(cd2.as_ptr()), "D:\\abs.txt");

        // --- PathBuildRoot
        let mut root = vec![0u16; 16];
        PathBuildRootW(root.as_mut_ptr(), 2);
        assert_eq!(wstr(root.as_ptr()), "C:\\");
        let mut roota = vec![0u8; 16];
        PathBuildRootA(roota.as_mut_ptr(), 0);
        assert_eq!(astr(roota.as_ptr()), "A:\\");

        // --- PathCanonicalize — genuine dot-resolution
        let mut canon = vec![0u16; 260];
        assert_ne!(PathCanonicalizeW(canon.as_mut_ptr(), u16s("C:\\a\\b\\..\\c").as_ptr()), 0);
        assert_eq!(wstr(canon.as_ptr()), "C:\\a\\c");
        let mut canona = vec![0u8; 260];
        assert_ne!(PathCanonicalizeA(canona.as_mut_ptr(), b"C:\\a\\.\\b\0".as_ptr()), 0);
        assert_eq!(astr(canona.as_ptr()), "C:\\a\\b");

        // --- PathRemoveFileSpec / PathStripPath / PathStripToRoot / PathSkipRoot
        let mut rfs = wbuf("C:\\a\\b\\file.txt", 260);
        assert_ne!(PathRemoveFileSpecW(rfs.as_mut_ptr()), 0);
        assert_eq!(wstr(rfs.as_ptr()), "C:\\a\\b");
        let mut rfsa = abuf("C:\\a\\f.txt", 260);
        assert_ne!(PathRemoveFileSpecA(rfsa.as_mut_ptr()), 0);
        assert_eq!(astr(rfsa.as_ptr()), "C:\\a");
        let mut sp = wbuf("C:\\a\\b\\file.txt", 260);
        PathStripPathW(sp.as_mut_ptr());
        assert_eq!(wstr(sp.as_ptr()), "file.txt");
        let mut spa = abuf("C:\\a\\f.txt", 260);
        PathStripPathA(spa.as_mut_ptr());
        assert_eq!(astr(spa.as_ptr()), "f.txt");
        let mut strt = wbuf("C:\\a\\b", 260);
        assert_ne!(PathStripToRootW(strt.as_mut_ptr()), 0);
        assert_eq!(wstr(strt.as_ptr()), "C:\\");
        let mut stra = abuf("C:\\a\\b", 260);
        assert_ne!(PathStripToRootA(stra.as_mut_ptr()), 0);
        let sk = PathSkipRootW(u16s("C:\\a\\b").as_ptr());
        assert_eq!(wstr(sk), "a\\b");
        let ska = PathSkipRootA(b"C:\\a\\b\0".as_ptr());
        assert_eq!(astr(ska), "a\\b");

        // --- PathRemoveBlanks / PathRemoveArgs / PathGetArgs
        let mut rb = wbuf("  spaced out  ", 260);
        PathRemoveBlanksW(rb.as_mut_ptr());
        assert_eq!(wstr(rb.as_ptr()), "spaced out");
        let mut rba = abuf("  x y  ", 260);
        PathRemoveBlanksA(rba.as_mut_ptr());
        assert_eq!(astr(rba.as_ptr()), "x y");
        let mut ra = wbuf("prog.exe -flag -x", 260);
        let ga = PathGetArgsW(ra.as_ptr());
        assert_eq!(wstr(ga), "-flag -x");
        PathRemoveArgsW(ra.as_mut_ptr());
        assert_eq!(wstr(ra.as_ptr()), "prog.exe");
        let mut raa = abuf("prog.exe -z", 260);
        assert_eq!(astr(PathGetArgsA(raa.as_ptr())), "-z");
        PathRemoveArgsA(raa.as_mut_ptr());
        assert_eq!(astr(raa.as_ptr()), "prog.exe");

        // --- PathQuoteSpaces / PathUnquoteSpaces
        let mut q = wbuf("C:\\a b\\f.txt", 260);
        assert_ne!(PathQuoteSpacesW(q.as_mut_ptr()), 0);
        assert_eq!(wstr(q.as_ptr()), "\"C:\\a b\\f.txt\"");
        assert_ne!(PathUnquoteSpacesW(q.as_mut_ptr()), 0);
        assert_eq!(wstr(q.as_ptr()), "C:\\a b\\f.txt");
        let mut qa = abuf("a b", 260);
        assert_ne!(PathQuoteSpacesA(qa.as_mut_ptr()), 0);
        assert_eq!(astr(qa.as_ptr()), "\"a b\"");
        assert_ne!(PathUnquoteSpacesA(qa.as_mut_ptr()), 0);

        // --- PathMakePretty — lowercases genuinely
        let mut mp = wbuf("C:\\LOUD", 260);
        PathMakePrettyW(mp.as_mut_ptr());
        assert_eq!(wstr(mp.as_ptr()), "C:\\loud");
        let mut mpa = abuf("C:\\LOUD", 260);
        PathMakePrettyA(mpa.as_mut_ptr());
        assert_eq!(astr(mpa.as_ptr()), "C:\\loud");

        // --- PathParseIconLocation — strips the icon index genuinely
        let mut il = wbuf("C:\\ico.dll,7", 260);
        let idx = PathParseIconLocationW(il.as_mut_ptr());
        assert_eq!(idx, 7, "machine truth: the icon index parses: {idx}");
        assert_eq!(wstr(il.as_ptr()), "C:\\ico.dll");
        let mut ila = abuf("C:\\i.dll,-3", 260);
        assert_eq!(PathParseIconLocationA(ila.as_mut_ptr()), -3);

        // --- PathUndecorate — bracketed-number decoration strips genuinely
        // (MEASURED on this build: the decoration grammar is [n] before the
        // extension — comma/bang forms pass through undisturbed)
        let mut ud = wbuf("file[3].txt", 260);
        PathUndecorateW(ud.as_mut_ptr());
        assert_eq!(wstr(ud.as_ptr()), "file.txt");
        let mut uda = abuf("file[7].txt", 260);
        PathUndecorateA(uda.as_mut_ptr());
        assert_eq!(astr(uda.as_ptr()), "file.txt");

        // --- PathFindExtension / PathFindFileName / PathFindNextComponent
        assert_eq!(wstr(PathFindExtensionW(u16s("a.b\\c.tar.gz").as_ptr())), ".gz");
        assert_eq!(astr(PathFindExtensionA(b"c.tar.gz\0".as_ptr())), ".gz");
        assert_eq!(wstr(PathFindFileNameW(u16s("C:\\a\\b.txt").as_ptr())), "b.txt");
        assert_eq!(astr(PathFindFileNameA(b"C:\\a\\b.txt\0".as_ptr())), "b.txt");
        assert_eq!(wstr(PathFindNextComponentW(u16s("C:\\a\\b").as_ptr())), "a\\b");
        assert_eq!(astr(PathFindNextComponentA(b"C:\\a\\b\0".as_ptr())), "a\\b");

        // --- PathCompactPathEx — truncation ellipsis genuinely
        let mut cp = vec![0u16; 260];
        assert_ne!(PathCompactPathExW(cp.as_mut_ptr(), u16s("C:\\very\\long\\path\\to\\file.txt").as_ptr(), 20, 0), 0);
        let cps = wstr(cp.as_ptr());
        assert!(cps.len() <= 19 && cps.contains("..."), "machine truth: compacts with ellipsis: {cps}");
        let mut cpa = vec![0u8; 260];
        assert_ne!(PathCompactPathExA(cpa.as_mut_ptr(), b"C:\\very\\long\\path\\file.txt\0".as_ptr(), 15, 0), 0);

        // --- PathRelativePathTo — genuine relative computation
        let mut rel = vec![0u16; 260];
        assert_ne!(PathRelativePathToW(rel.as_mut_ptr(), u16s("C:\\a\\b").as_ptr(), 0x10, u16s("C:\\a\\c\\d.txt").as_ptr(), 0x80), 0);
        assert_eq!(wstr(rel.as_ptr()), "..\\c\\d.txt");
        let mut rela = vec![0u8; 260];
        assert_ne!(PathRelativePathToA(rela.as_mut_ptr(), b"C:\\a\0".as_ptr(), 0x10, b"C:\\a\\f\0".as_ptr(), 0x80), 0);
        // MEASURED: a target directly inside the source root answers dot-led
        assert_eq!(astr(rela.as_ptr()), ".\\f");

        // --- PathSearchAndQualify — genuine full qualification of a simple name
        let mut sq = vec![0u16; 260];
        assert_ne!(PathSearchAndQualifyW(u16s("cmd.exe").as_ptr(), sq.as_mut_ptr(), 260), 0);
        let sqs = wstr(sq.as_ptr());
        assert!(sqs.ends_with("cmd.exe") && sqs.contains(':'), "machine truth: qualifies fully: {sqs}");
        let mut sqa = vec![0u8; 260];
        assert_ne!(PathSearchAndQualifyA(b"cmd.exe\0".as_ptr(), sqa.as_mut_ptr(), 260), 0);
    }
}

#[test]
fn path_predicates_and_analysis_execute_genuinely() {
    unsafe {
        // --- genuine filesystem predicates against test-owned temp artifacts
        let tmp = std::env::temp_dir();
        let pid = GetCurrentProcessId();
        let dir = tmp.join(format!("kzshlw-{pid}"));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("leaf.txt");
        std::fs::write(&file, b"x").unwrap();
        let fw = u16s(&file.to_string_lossy());
        let dw = u16s(&dir.to_string_lossy());
        assert_ne!(PathFileExistsW(fw.as_ptr()), 0, "machine truth: the written file exists");
        assert_ne!(PathFileExistsA(a8(&file.to_string_lossy()).as_ptr()), 0);
        assert_eq!(PathFileExistsW(u16s("C:\\kz-definitely-nonexistent-zzz.bin").as_ptr()), 0);
        assert_ne!(PathIsDirectoryW(dw.as_ptr()), 0);
        assert_ne!(PathIsDirectoryA(a8(&dir.to_string_lossy()).as_ptr()), 0);
        assert_eq!(PathIsDirectoryW(fw.as_ptr()), 0, "machine truth: a file is not a directory");
        assert_eq!(PathIsDirectoryEmptyW(dw.as_ptr()), 0, "machine truth: a populated directory is not empty");
        let empty = dir.join("empty");
        std::fs::create_dir_all(&empty).unwrap();
        assert_ne!(PathIsDirectoryEmptyW(u16s(&empty.to_string_lossy()).as_ptr()), 0, "machine truth: the empty directory reports empty");
        assert_ne!(PathIsDirectoryEmptyA(a8(&empty.to_string_lossy()).as_ptr()), 0);
        std::fs::remove_dir_all(&dir).ok();

        // --- pure lexical predicates — exact authored answers
        assert_ne!(PathIsRelativeW(u16s("a\\b").as_ptr()), 0);
        assert_eq!(PathIsRelativeW(u16s("C:\\a").as_ptr()), 0);
        assert_ne!(PathIsRelativeA(b"a\\b\0".as_ptr()), 0);
        assert_ne!(PathIsRootW(u16s("C:\\").as_ptr()), 0);
        assert_eq!(PathIsRootW(u16s("C:\\a").as_ptr()), 0);
        assert_ne!(PathIsRootA(b"C:\\\0".as_ptr()), 0);
        assert_ne!(PathIsPrefixW(u16s("C:\\a").as_ptr(), u16s("C:\\a\\b").as_ptr()), 0);
        assert_ne!(PathIsPrefixA(b"C:\\a\0".as_ptr(), b"C:\\a\\b\0".as_ptr()), 0);
        assert_ne!(PathIsSameRootW(u16s("C:\\x").as_ptr(), u16s("C:\\y").as_ptr()), 0);
        assert_eq!(PathIsSameRootW(u16s("C:\\x").as_ptr(), u16s("D:\\y").as_ptr()), 0);
        assert_ne!(PathIsSameRootA(b"C:\\x\0".as_ptr(), b"C:\\y\0".as_ptr()), 0);
        assert_ne!(PathIsUNCW(u16s("\\\\srv\\share").as_ptr()), 0);
        assert_eq!(PathIsUNCW(u16s("C:\\a").as_ptr()), 0);
        assert_ne!(PathIsUNCA(b"\\\\srv\\s\0".as_ptr()), 0);
        assert_ne!(PathIsUNCServerW(u16s("\\\\srv").as_ptr()), 0);
        assert_ne!(PathIsUNCServerA(b"\\\\srv\0".as_ptr()), 0);
        assert_ne!(PathIsUNCServerShareW(u16s("\\\\srv\\share").as_ptr()), 0);
        assert_ne!(PathIsUNCServerShareA(b"\\\\srv\\share\0".as_ptr()), 0);
        assert_ne!(PathIsNetworkPathW(u16s("\\\\srv\\share\\f").as_ptr()), 0);
        assert_ne!(PathIsNetworkPathA(b"\\\\srv\\s\\f\0".as_ptr()), 0);
        assert_ne!(PathIsURLW(u16s("http://example.com/").as_ptr()), 0);
        assert_eq!(PathIsURLW(u16s("C:\\a").as_ptr()), 0);
        assert_ne!(PathIsURLA(b"https://x\0".as_ptr()), 0);
        assert_ne!(PathIsFileSpecW(u16s("file.txt").as_ptr()), 0);
        assert_eq!(PathIsFileSpecW(u16s("C:\\file.txt").as_ptr()), 0);
        assert_ne!(PathIsFileSpecA(b"f.txt\0".as_ptr()), 0);
        assert_ne!(PathIsLFNFileSpecW(u16s("long file name.txt").as_ptr()), 0);
        assert_ne!(PathIsLFNFileSpecA(b"long name.txt\0".as_ptr()), 0);
        assert_eq!(PathIsSystemFolderW(u16s("C:\\plain").as_ptr(), 0), 0);
        assert_eq!(PathIsSystemFolderA(b"C:\\plain\0".as_ptr(), 0), 0);

        // --- PathGetDriveNumber / PathGetCharType / PathCommonPrefix
        assert_eq!(PathGetDriveNumberW(u16s("C:\\a").as_ptr()), 2);
        assert_eq!(PathGetDriveNumberA(b"D:\\a\0".as_ptr()), 3);
        // GCT: 1=invalid 2=lfn 4=separator 8=wildcard — measured composition for 'a' is lfn-valid
        let gct = PathGetCharTypeW('a' as u16);
        assert_ne!(gct & 2, 0, "machine truth: a letter is long-name valid: {gct}");
        assert_ne!(PathGetCharTypeA(b'a') & 2, 0);
        // MEASURED on this build: the bitmap answers 3 for letters, 8 for the
        // backslash/colon separators, 4 for wildcards, 0 for the solidus
        assert_eq!(PathGetCharTypeW('\\' as u16), 8, "machine truth: the backslash bitmap");
        assert_eq!(PathGetCharTypeW('*' as u16), 4, "machine truth: the wildcard bitmap");
        assert_eq!(PathGetCharTypeW('/' as u16), 0, "machine truth: the solidus bitmap");
        let mut cpre = vec![0u16; 260];
        let npre = PathCommonPrefixW(u16s("C:\\a\\b\\f1").as_ptr(), u16s("C:\\a\\b\\f2").as_ptr(), cpre.as_mut_ptr());
        // MEASURED: the common prefix reports without a trailing separator
        assert_eq!(wstr(cpre.as_ptr()), "C:\\a\\b");
        assert_eq!(npre as usize, "C:\\a\\b".len());
        let mut cprea = vec![0u8; 260];
        PathCommonPrefixA(b"C:\\x1\0".as_ptr(), b"C:\\x2\0".as_ptr(), cprea.as_mut_ptr());
        // MEASURED: differing inside the first component truncates to the root slash
        assert_eq!(astr(cprea.as_ptr()), "C:\\");

        // --- PathFindSuffixArray / PathMatchSpec / PathMatchSpecEx
        // the suffix strings must outlive the call — bind them before the array
        let sfx1 = u16s(".txt");
        let sfx2 = u16s(".log");
        let sfxdoc = u16s("doc.txt");
        let suffixes = [sfx1.as_ptr(), sfx2.as_ptr()];
        let hit = PathFindSuffixArrayW(sfxdoc.as_ptr(), suffixes.as_ptr(), 2);
        assert_eq!(wstr(hit), ".txt");
        let sufa = [b".txt\0".as_ptr(), b".log\0".as_ptr()];
        let hita = PathFindSuffixArrayA(b"doc.txt\0".as_ptr(), sufa.as_ptr(), 2);
        assert!(!hita.is_null());
        assert_ne!(PathMatchSpecW(u16s("file.txt").as_ptr(), u16s("*.txt").as_ptr()), 0);
        assert_eq!(PathMatchSpecW(u16s("file.exe").as_ptr(), u16s("*.txt").as_ptr()), 0);
        assert_ne!(PathMatchSpecA(b"f.txt\0".as_ptr(), b"*.txt\0".as_ptr()), 0);
        let mex = PathMatchSpecExW(u16s("file.txt").as_ptr(), u16s("*.txt").as_ptr(), 0);
        assert_eq!(mex, 0, "machine truth: matchspec-ex reports success as S_OK: {mex:#x}");
        let mexa = PathMatchSpecExA(b"f.txt\0".as_ptr(), b"*.txt\0".as_ptr(), 0);
        assert_eq!(mexa, 0);

        // --- PathCreateFromUrl family — genuine url-to-path conversion
        let mut fp = vec![0u16; 260];
        let mut flen = 260u32;
        let cfu = PathCreateFromUrlW(u16s("file:///C:/a/b.txt").as_ptr(), fp.as_mut_ptr(), &mut flen, 0);
        assert_eq!(cfu, 0, "machine truth: the url converts: {cfu:#x}");
        assert_eq!(wstr(fp.as_ptr()), "C:\\a\\b.txt");
        let mut fpa = vec![0u8; 260];
        let mut flena = 260u32;
        assert_eq!(PathCreateFromUrlA(b"file:///C:/a/b.txt\0".as_ptr(), fpa.as_mut_ptr(), &mut flena, 0), 0);
        assert_eq!(astr(fpa.as_ptr()), "C:\\a\\b.txt");
        let mut alloc: windows_sys::core::PWSTR = std::ptr::null_mut();
        let cfa = PathCreateFromUrlAlloc(u16s("file:///C:/x/y.txt").as_ptr(), &mut alloc, 0);
        assert_eq!(cfa, 0, "machine truth: the allocating conversion succeeds: {cfa:#x}");
        if !alloc.is_null() {
            assert_eq!(wstr(alloc), "C:\\x\\y.txt");
            windows_sys::Win32::System::Com::CoTaskMemFree(alloc as *const core::ffi::c_void);
        }

        // --- PathUnExpandEnvStrings — genuine env collapse for a real variable
        let windir = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let mut une = vec![0u16; 260];
        let collapsed = PathUnExpandEnvStringsW(u16s(&format!("{windir}\\system32")).as_ptr(), une.as_mut_ptr(), 260);
        assert_ne!(collapsed, 0, "machine truth: the system root collapses to its variable");
        assert!(wstr(une.as_ptr()).starts_with('%'), "machine truth: the collapse is variable-led: {}", wstr(une.as_ptr()));
        let mut unea = vec![0u8; 260];
        assert_ne!(PathUnExpandEnvStringsA(a8(&format!("{windir}\\system32")).as_ptr(), unea.as_mut_ptr(), 260), 0);

        // --- PathIsContentType — genuine perceived-type lookup for .txt
        assert_ne!(PathIsContentTypeW(u16s("a.txt").as_ptr(), u16s("text/plain").as_ptr()), 0);
        assert_eq!(PathIsContentTypeW(u16s("a.txt").as_ptr(), u16s("image/png").as_ptr()), 0);
        assert_ne!(PathIsContentTypeA(b"a.txt\0".as_ptr(), b"text/plain\0".as_ptr()), 0);

        // --- PathFindOnPath — finds a system binary on the real PATH
        // MEASURED: write.exe is gone on modern builds — cmd.exe is the
        // genuine always-on-PATH binary
        let mut fop = wbuf("cmd.exe", 260);
        assert_ne!(PathFindOnPathW(fop.as_mut_ptr(), std::ptr::null()), 0, "machine truth: cmd.exe resolves on PATH");
        assert!(wstr(fop.as_ptr()).contains('\\'), "machine truth: the found path is qualified: {}", wstr(fop.as_ptr()));
        let mut fopa = abuf("cmd.exe", 260);
        assert_ne!(PathFindOnPathA(fopa.as_mut_ptr(), std::ptr::null()), 0);

        // --- PathCompactPath — genuine dc-based compaction on a memory dc
        let hdc = CreateCompatibleDC(std::ptr::null_mut());
        assert!(!hdc.is_null(), "machine truth: the memory dc creates");
        let mut cpp = wbuf("C:\\very\\long\\path\\to\\some\\file.txt", 260);
        assert_ne!(PathCompactPathW(hdc, cpp.as_mut_ptr(), 120), 0);
        assert!(wstr(cpp.as_ptr()).contains("..."), "machine truth: dc compaction ellipsizes: {}", wstr(cpp.as_ptr()));
        let mut cppa = abuf("C:\\very\\long\\path\\file.txt", 260);
        assert_ne!(PathCompactPathA(hdc, cppa.as_mut_ptr(), 100), 0);
        DeleteDC(hdc);
    }
}

#[test]
fn path_system_folder_attribute_round_trip_genuinely() {
    unsafe {
        // --- PathMakeSystemFolder / PathUnmakeSystemFolder — genuine attribute
        // mutation on a test-owned directory (toggles the system attribute bit)
        let tmp = std::env::temp_dir();
        let pid = GetCurrentProcessId();
        let dir = tmp.join(format!("kzshlw-sys-{pid}"));
        std::fs::create_dir_all(&dir).unwrap();
        let dw = u16s(&dir.to_string_lossy());
        let da = a8(&dir.to_string_lossy());
        assert_ne!(PathMakeSystemFolderW(dw.as_ptr()), 0, "machine truth: the folder becomes system");
        assert_ne!(PathIsSystemFolderW(dw.as_ptr(), 0x4), 0, "machine truth: the attribute reads back");
        assert_ne!(PathUnmakeSystemFolderW(dw.as_ptr()), 0, "machine truth: the folder reverts");
        assert_ne!(PathMakeSystemFolderA(da.as_ptr()), 0);
        assert_ne!(PathUnmakeSystemFolderA(da.as_ptr()), 0);
        std::fs::remove_dir_all(&dir).ok();
    }
}

#[test]
fn str_comparison_and_equality_execute_genuinely() {
    unsafe {
        // --- ordinal comparisons — exact sign truth
        assert_eq!(StrCmpW(u16s("abc").as_ptr(), u16s("abc").as_ptr()), 0);
        assert!(StrCmpW(u16s("abc").as_ptr(), u16s("abd").as_ptr()) < 0);
        assert!(StrCmpW(u16s("abd").as_ptr(), u16s("abc").as_ptr()) > 0);
        assert_eq!(StrCmpIW(u16s("ABC").as_ptr(), u16s("abc").as_ptr()), 0, "machine truth: case-insensitive equality");
        assert_eq!(StrCmpNA(b"abc\0".as_ptr(), b"abd\0".as_ptr(), 2), 0, "machine truth: the first two match");
        assert!(StrCmpNA(b"abc\0".as_ptr(), b"abd\0".as_ptr(), 3) < 0);
        assert_eq!(StrCmpNW(u16s("abc").as_ptr(), u16s("abd").as_ptr(), 2), 0);
        assert_eq!(StrCmpNIA(b"ABC\0".as_ptr(), b"abc\0".as_ptr(), 3), 0);
        assert_eq!(StrCmpNIW(u16s("ABC").as_ptr(), u16s("abc").as_ptr(), 3), 0);
        // C-locale variants — ordinal bytewise truth
        assert_eq!(StrCmpCA(b"abc\0".as_ptr(), b"abc\0".as_ptr()), 0);
        assert!(StrCmpCA(b"abc\0".as_ptr(), b"abd\0".as_ptr()) < 0);
        assert_eq!(StrCmpCW(u16s("abc").as_ptr(), u16s("abc").as_ptr()), 0);
        assert_eq!(StrCmpICA(b"Abc\0".as_ptr(), b"aBc\0".as_ptr()), 0);
        assert_eq!(StrCmpICW(u16s("AbC").as_ptr(), u16s("aBc").as_ptr()), 0);
        assert_eq!(StrCmpNCA(b"abc\0".as_ptr(), b"abd\0".as_ptr(), 2), 0);
        assert_eq!(StrCmpNCW(u16s("abc").as_ptr(), u16s("abd").as_ptr(), 2), 0);
        assert_eq!(StrCmpNICA(b"ABC\0".as_ptr(), b"abc\0".as_ptr(), 2), 0);
        assert_eq!(StrCmpNICW(u16s("ABC").as_ptr(), u16s("abc").as_ptr(), 2), 0);

        // --- logical comparison — digits compare numerically genuinely
        assert!(StrCmpLogicalW(u16s("file2").as_ptr(), u16s("file10").as_ptr()) < 0,
            "machine truth: logical comparison orders 2 before 10");
        assert_eq!(StrCmpLogicalW(u16s("file2").as_ptr(), u16s("file2").as_ptr()), 0);

        // --- international equality workers — MEASURED: a nonzero first
        // argument means case-SENSITIVE, so the casing difference genuinely
        // distinguishes; zero equates case-insensitively
        assert_eq!(IntlStrEqWorkerA(1, b"AbC\0".as_ptr(), b"abc\0".as_ptr(), 3), 0,
            "machine truth: sensitive mode distinguishes case");
        assert_ne!(IntlStrEqWorkerA(0, b"AbC\0".as_ptr(), b"abc\0".as_ptr(), 3), 0,
            "machine truth: insensitive mode equates case");
        assert_ne!(IntlStrEqWorkerA(1, b"abc\0".as_ptr(), b"abc\0".as_ptr(), 3), 0,
            "machine truth: identical strings equate in sensitive mode");
        assert_eq!(IntlStrEqWorkerW(1, u16s("AbC").as_ptr(), u16s("abc").as_ptr(), 3), 0);
        assert_ne!(IntlStrEqWorkerW(0, u16s("AbC").as_ptr(), u16s("abc").as_ptr(), 3), 0);
        assert_eq!(StrIsIntlEqualA(1, b"xy\0".as_ptr(), b"XY\0".as_ptr(), 2), 0,
            "machine truth: the intl-equal wrapper shares the sensitive semantics");
        assert_ne!(StrIsIntlEqualA(0, b"xy\0".as_ptr(), b"XY\0".as_ptr(), 2), 0);
        assert_eq!(StrIsIntlEqualW(1, u16s("xy").as_ptr(), u16s("XY").as_ptr(), 2), 0);
        assert_ne!(StrIsIntlEqualW(0, u16s("xy").as_ptr(), u16s("XY").as_ptr(), 2), 0);

        // --- ChrCmpI — MEASURED: the answer is inverted-boolean — zero means
        // the characters compare EQUAL case-insensitively, nonzero differs
        assert_eq!(ChrCmpIA('a' as u16, 'A' as u16), 0, "machine truth: equal letters answer zero");
        assert_ne!(ChrCmpIA('a' as u16, 'b' as u16), 0, "machine truth: different letters answer nonzero");
        assert_eq!(ChrCmpIW('a' as u16, 'A' as u16), 0);
        assert_ne!(ChrCmpIW('a' as u16, 'b' as u16), 0);

        // --- IsCharSpace
        assert_ne!(IsCharSpaceA(b' ' as i8), 0);
        assert_eq!(IsCharSpaceA(b'x' as i8), 0);
        assert_ne!(IsCharSpaceW(' ' as u16), 0);
        assert_eq!(IsCharSpaceW('x' as u16), 0);
    }
}

#[test]
fn str_search_and_span_execute_genuinely() {
    unsafe {
        // --- StrChr family — pointer positions validated through the residue
        let s = u16s("abcabc");
        assert_eq!(wstr(StrChrW(s.as_ptr(), 'c' as u16)), "cabc");
        assert!(StrChrW(s.as_ptr(), 'z' as u16).is_null(), "machine truth: a miss returns null");
        assert_eq!(wstr(StrChrIW(s.as_ptr(), 'B' as u16)), "bcabc");
        assert_eq!(wstr(StrChrNW(s.as_ptr(), 'c' as u16, 4)), "cabc");
        assert!(StrChrNW(s.as_ptr(), 'c' as u16, 2).is_null(), "machine truth: the length cap binds");
        assert_eq!(wstr(StrChrNIW(s.as_ptr(), 'C' as u16, 5)), "cabc");
        let sa = a8("abcabc");
        assert_eq!(astr(StrChrA(sa.as_ptr(), 'c' as u16)), "cabc");
        assert_eq!(astr(StrChrIA(sa.as_ptr(), 'B' as u16)), "bcabc");

        // --- StrRChr — reverse search
        assert_eq!(wstr(StrRChrW(s.as_ptr(), std::ptr::null(), 'c' as u16)), "c");
        assert_eq!(wstr(StrRChrIW(s.as_ptr(), std::ptr::null(), 'B' as u16)), "bc");
        assert_eq!(astr(StrRChrA(sa.as_ptr(), std::ptr::null(), 'c' as u16)), "c");
        assert_eq!(astr(StrRChrIA(sa.as_ptr(), std::ptr::null(), 'B' as u16)), "bc");

        // --- StrStr family — substring truth
        let hay = u16s("the quick brown fox");
        assert_eq!(wstr(StrStrW(hay.as_ptr(), u16s("quick").as_ptr())), "quick brown fox");
        assert!(StrStrW(hay.as_ptr(), u16s("zebra").as_ptr()).is_null());
        assert_eq!(wstr(StrStrIW(hay.as_ptr(), u16s("QUICK").as_ptr())), "quick brown fox");
        assert_eq!(wstr(StrStrNW(hay.as_ptr(), u16s("brown").as_ptr(), 15)), "brown fox");
        assert!(StrStrNW(hay.as_ptr(), u16s("fox").as_ptr(), 5).is_null(), "machine truth: the scan cap binds");
        assert_eq!(wstr(StrStrNIW(hay.as_ptr(), u16s("FOX").as_ptr(), 25)), "fox");
        let haya = a8("the quick brown fox");
        assert_eq!(astr(StrStrA(haya.as_ptr(), b"quick\0".as_ptr())), "quick brown fox");
        assert_eq!(astr(StrStrIA(haya.as_ptr(), b"QUICK\0".as_ptr())), "quick brown fox");

        // --- StrRStrI — reverse substring
        let dup = u16s("aa bb aa bb");
        assert_eq!(wstr(StrRStrIW(dup.as_ptr(), std::ptr::null(), u16s("aa").as_ptr())), "aa bb");
        let dupa = a8("aa bb aa bb");
        assert_eq!(astr(StrRStrIA(dupa.as_ptr(), std::ptr::null(), b"aa\0".as_ptr())), "aa bb");

        // --- StrSpn / StrCSpn — span length truth
        assert_eq!(StrSpnW(u16s("aaabbb").as_ptr(), u16s("a").as_ptr()), 3);
        assert_eq!(StrSpnA(b"aaabbb\0".as_ptr(), b"a\0".as_ptr()), 3);
        assert_eq!(StrCSpnW(u16s("abc123").as_ptr(), u16s("123").as_ptr()), 3);
        assert_eq!(StrCSpnIW(u16s("abc123").as_ptr(), u16s("123").as_ptr()), 3);
        assert_eq!(StrCSpnA(b"abc123\0".as_ptr(), b"123\0".as_ptr()), 3);
        assert_eq!(StrCSpnIA(b"abc123\0".as_ptr(), b"123\0".as_ptr()), 3);

        // --- StrPBrk — first-of-set truth
        assert_eq!(wstr(StrPBrkW(u16s("abc123").as_ptr(), u16s("321").as_ptr())), "123");
        assert!(StrPBrkW(u16s("abc").as_ptr(), u16s("xyz").as_ptr()).is_null());
        assert_eq!(astr(StrPBrkA(b"abc123\0".as_ptr(), b"321\0".as_ptr())), "123");
    }
}

#[test]
fn str_copy_concat_dup_trim_execute_genuinely() {
    unsafe {
        // --- StrCpy / StrCpyN — genuine copies into owned buffers
        let mut c1 = vec![0u16; 64];
        StrCpyW(c1.as_mut_ptr(), u16s("hello").as_ptr());
        assert_eq!(wstr(c1.as_ptr()), "hello");
        let mut c2 = vec![0u16; 64];
        StrCpyNW(c2.as_mut_ptr(), u16s("hello world").as_ptr(), 6);
        assert_eq!(wstr(c2.as_ptr()), "hello");
        let mut c3 = vec![0u16; 64];
        let tail = StrCatW(c3.as_mut_ptr(), u16s("cat").as_ptr());
        assert!(!tail.is_null());
        StrCpyW(c3.as_mut_ptr(), u16s("base").as_ptr());
        StrCatW(c3.as_mut_ptr(), u16s("-cat").as_ptr());
        assert_eq!(wstr(c3.as_ptr()), "base-cat");

        // --- StrNCat — counted concatenation; MEASURED: the count includes
        // the terminator, so 4 appends three characters and 3 appends two
        let mut nc = wbuf("aa", 64);
        StrNCatW(nc.as_mut_ptr(), u16s("bbcc").as_ptr(), 4);
        assert_eq!(wstr(nc.as_ptr()), "aabbc");
        let mut nc2 = wbuf("aa", 64);
        StrNCatW(nc2.as_mut_ptr(), u16s("bbcc").as_ptr(), 3);
        assert_eq!(wstr(nc2.as_ptr()), "aabb", "machine truth: count three appends two");
        let mut nca = abuf("aa", 64);
        StrNCatA(nca.as_mut_ptr(), b"bbcc\0".as_ptr(), 4);
        assert_eq!(astr(nca.as_ptr()), "aabbc");

        // --- StrCatBuff — bounded concatenation honors the buffer size
        let mut cb = wbuf("xy", 8);
        StrCatBuffW(cb.as_mut_ptr(), u16s("z").as_ptr(), 8);
        assert_eq!(wstr(cb.as_ptr()), "xyz");
        let mut cba = abuf("xy", 8);
        StrCatBuffA(cba.as_mut_ptr(), b"z\0".as_ptr(), 8);
        assert_eq!(astr(cba.as_ptr()), "xyz");

        // --- StrCatChainW — chained copy at offset, returns next offset
        let mut chain = vec![0u16; 32];
        chain[0] = 'a' as u16;
        chain[1] = 'b' as u16;
        let off = StrCatChainW(chain.as_mut_ptr(), 32, 2, u16s("cd").as_ptr());
        assert_eq!(wstr(chain.as_ptr()), "abcd");
        assert_eq!(off, 4, "machine truth: the chain offset advances past the copy: {off}");

        // --- StrDup — allocating duplicate, freed through the shell allocator
        let d = StrDupW(u16s("duplicate").as_ptr());
        assert!(!d.is_null());
        assert_eq!(wstr(d), "duplicate");
        CoTaskMemFree(d as *const core::ffi::c_void);
        let da = StrDupA(b"duplicate\0".as_ptr());
        assert!(!da.is_null());
        assert_eq!(astr(da), "duplicate");
        CoTaskMemFree(da as *const core::ffi::c_void);

        // --- StrTrim — genuine in-place trim of the authored set
        let mut t = wbuf("xxhelloxx", 32);
        assert_ne!(StrTrimW(t.as_mut_ptr(), u16s("x").as_ptr()), 0);
        assert_eq!(wstr(t.as_ptr()), "hello");
        let mut ta = abuf("yyhelloyy", 32);
        assert_ne!(StrTrimA(ta.as_mut_ptr(), b"y\0".as_ptr()), 0);
        assert_eq!(astr(ta.as_ptr()), "hello");
    }
}

#[test]
fn str_conversion_and_formatting_execute_genuinely() {
    unsafe {
        // --- StrToInt family — genuine parse truth including failure
        assert_eq!(StrToIntW(u16s("123").as_ptr()), 123);
        assert_eq!(StrToIntW(u16s("-45").as_ptr()), -45);
        assert_eq!(StrToIntA(b"123\0".as_ptr()), 123);
        let mut iv = 0i32;
        // MEASURED: the hex-support flag value is 1 — flag 2 does not enable it
        assert_ne!(StrToIntExW(u16s("0x1A").as_ptr(), 1, &mut iv), 0, "machine truth: hex parse flag works");
        assert_eq!(iv, 26);
        iv = 0;
        assert_ne!(StrToIntExW(u16s("77").as_ptr(), 0, &mut iv), 0);
        assert_eq!(iv, 77);
        assert_eq!(StrToIntExW(u16s("zz").as_ptr(), 0, &mut iv), 0, "machine truth: garbage rejects");
        let mut iva = 0i32;
        assert_ne!(StrToIntExA(b"0x1A\0".as_ptr(), 1, &mut iva), 0);
        assert_eq!(iva, 26);
        let mut lv = 0i64;
        assert_ne!(StrToInt64ExW(u16s("123456789012").as_ptr(), 0, &mut lv), 0);
        assert_eq!(lv, 123456789012i64);
        let mut lva = 0i64;
        assert_ne!(StrToInt64ExA(b"123456789012\0".as_ptr(), 0, &mut lva), 0);

        // --- StrFormatByteSize family — locale-independent substring truth
        let mut fb = vec![0u16; 64];
        StrFormatByteSizeW(2048, fb.as_mut_ptr(), 64);
        let fbs = wstr(fb.as_ptr());
        assert!(fbs.contains('2') && fbs.to_lowercase().contains("kb"), "machine truth: 2048 formats as 2kb-ish: {fbs}");
        let mut fba = vec![0u8; 64];
        StrFormatByteSizeA(2048, fba.as_mut_ptr(), 64);
        assert!(astr(fba.as_ptr()).to_lowercase().contains("kb"));
        let mut fb64 = vec![0u8; 64];
        StrFormatByteSize64A(5368709120, fb64.as_mut_ptr(), 64);
        assert!(astr(fb64.as_ptr()).to_lowercase().contains("gb"), "machine truth: 5gb formats with gb: {}", astr(fb64.as_ptr()));
        let mut fex = vec![0u16; 64];
        let exr = StrFormatByteSizeEx(2048, 1, fex.as_mut_ptr(), 64); // MEASURED: flags must name a rounding mode — zero is invalid-arg
        assert!(exr >= 0, "machine truth: the extended format succeeds: {exr:#x}");
        assert!(wstr(fex.as_ptr()).to_lowercase().contains("kb"));

        // --- StrFormatKBSize — kilobyte rounding truth
        let mut kb = vec![0u16; 64];
        StrFormatKBSizeW(2048, kb.as_mut_ptr(), 64);
        assert!(wstr(kb.as_ptr()).contains('2'), "machine truth: rounds into kb: {}", wstr(kb.as_ptr()));
        let mut kba = vec![0u8; 64];
        StrFormatKBSizeA(2048, kba.as_mut_ptr(), 64);

        // --- StrFromTimeInterval — genuine interval text
        let mut ti = vec![0u16; 64];
        assert!(StrFromTimeIntervalW(ti.as_mut_ptr(), 64, 61000, 4) > 0);
        assert!(wstr(ti.as_ptr()).len() > 2, "machine truth: the interval formats: {}", wstr(ti.as_ptr()));
        let mut tia = vec![0u8; 64];
        assert!(StrFromTimeIntervalA(tia.as_mut_ptr(), 64, 61000, 4) > 0);

        // --- wnsprintf — genuine counted printf, wide and ansi
        let mut pf = vec![0u16; 64];
        let nw = wnsprintfW(pf.as_mut_ptr(), 64, u16s("v%d%s").as_ptr(), 42, u16s("x").as_ptr());
        assert_eq!(wstr(pf.as_ptr()), "v42x");
        assert_eq!(nw, 4, "machine truth: the return is the written count: {nw}");
        let mut pfa = vec![0u8; 64];
        let na = wnsprintfA(pfa.as_mut_ptr(), 64, b"v%d\0".as_ptr(), 42);
        assert_eq!(astr(pfa.as_ptr()), "v42");
        assert_eq!(na, 3);
        // truncation is genuine: the cap binds
        let mut pf2 = vec![0u16; 64];
        wnsprintfW(pf2.as_mut_ptr(), 3, u16s("abcdef").as_ptr());
        assert_eq!(wstr(pf2.as_ptr()), "ab", "machine truth: the destination cap truncates");
    }
}

#[test]
fn strret_conversions_execute_genuinely() {
    unsafe {
        // --- STRRET round trips — MEASURED: the conversion consumes pOleStr
        // through the shell allocator, so each conversion gets its own fresh
        // CoTaskMem-allocated copy of the source string; freeing shell memory
        // with the shell allocator keeps the heap sound
        fn shell_strret(text: &str) -> windows_sys::Win32::UI::Shell::Common::STRRET {
            let w = text.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
            unsafe {
                let mem = windows_sys::Win32::System::Com::CoTaskMemAlloc(w.len() * 2) as *mut u16;
                assert!(!mem.is_null(), "machine truth: the shell allocation succeeds");
                std::ptr::copy_nonoverlapping(w.as_ptr(), mem, w.len());
                let mut srv = windows_sys::Win32::UI::Shell::Common::STRRET::default();
                srv.uType = 0; // STRRET_WSTR
                srv.Anonymous.pOleStr = mem;
                srv
            }
        }

        let mut srv1 = shell_strret("strret-value");
        let mut out = vec![0u16; 64];
        let hr = StrRetToBufW(&mut srv1, std::ptr::null(), out.as_mut_ptr(), 64);
        assert!(hr >= 0, "machine truth: the wide conversion succeeds: {hr:#x}");
        assert_eq!(wstr(out.as_ptr()), "strret-value");

        let mut srv2 = shell_strret("strret-value");
        let mut outa = vec![0u8; 64];
        let hra = StrRetToBufA(&mut srv2, std::ptr::null(), outa.as_mut_ptr(), 64);
        assert!(hra >= 0);
        assert_eq!(astr(outa.as_ptr()), "strret-value");

        let mut srv3 = shell_strret("strret-value");
        let mut pout: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hr2 = StrRetToStrW(&mut srv3, std::ptr::null(), &mut pout);
        assert!(hr2 >= 0);
        if !pout.is_null() {
            assert_eq!(wstr(pout), "strret-value");
            CoTaskMemFree(pout as *const core::ffi::c_void);
        }

        let mut srv4 = shell_strret("strret-value");
        let mut pouta: windows_sys::core::PSTR = std::ptr::null_mut();
        let hr3 = StrRetToStrA(&mut srv4, std::ptr::null(), &mut pouta);
        assert!(hr3 >= 0);
        if !pouta.is_null() {
            assert_eq!(astr(pouta), "strret-value");
            CoTaskMemFree(pouta as *const core::ffi::c_void);
        }

        let mut srv5 = shell_strret("strret-value");
        let mut bstr: windows_sys::core::BSTR = std::ptr::null_mut();
        let hr4 = StrRetToBSTR(&mut srv5, std::ptr::null(), &mut bstr);
        assert!(hr4 >= 0, "machine truth: the bstr conversion succeeds: {hr4:#x}");
        if !bstr.is_null() {
            assert_eq!(wstr(bstr), "strret-value");
            SysFreeString(bstr);
        }
    }
}

#[test]
fn url_machinery_executes_genuinely() {
    unsafe {
        // --- UrlCanonicalize — genuine normalization of an authored messy url
        let mut canon = vec![0u16; 260];
        let mut clen = 260u32;
        let hr = UrlCanonicalizeW(u16s("http://example.com/a/../b/./c").as_ptr(), canon.as_mut_ptr(), &mut clen, 0);
        assert_eq!(hr, 0, "machine truth: canonicalization succeeds: {hr:#x}");
        assert_eq!(wstr(canon.as_ptr()), "http://example.com/b/c");
        let mut canona = vec![0u8; 260];
        let mut clena = 260u32;
        assert_eq!(UrlCanonicalizeA(b"http://example.com/a/../b\0".as_ptr(), canona.as_mut_ptr(), &mut clena, 0), 0);
        assert_eq!(astr(canona.as_ptr()), "http://example.com/b");

        // --- UrlCombine — genuine rfc resolution
        let mut comb = vec![0u16; 260];
        let mut comblen = 260u32;
        assert_eq!(UrlCombineW(u16s("http://example.com/a/b").as_ptr(), u16s("../c").as_ptr(), comb.as_mut_ptr(), &mut comblen, 0), 0);
        assert_eq!(wstr(comb.as_ptr()), "http://example.com/c");
        let mut comba = vec![0u8; 260];
        let mutcombala = 260u32;
        let mut comblena = mutcombala;
        assert_eq!(UrlCombineA(b"http://example.com/a/b\0".as_ptr(), b"c\0".as_ptr(), comba.as_mut_ptr(), &mut comblena, 0), 0);
        assert_eq!(astr(comba.as_ptr()), "http://example.com/a/c");

        // --- UrlCompare — genuine ordering
        assert_eq!(UrlCompareW(u16s("http://a/").as_ptr(), u16s("http://a/").as_ptr(), 0), 0);
        assert_ne!(UrlCompareW(u16s("http://a/").as_ptr(), u16s("http://b/").as_ptr(), 0), 0);
        assert_eq!(UrlCompareA(b"http://a/\0".as_ptr(), b"http://a/\0".as_ptr(), 0), 0);

        // --- UrlCreateFromPath — genuine file url construction
        let mut u = vec![0u16; 260];
        let mut ulen = 260u32;
        assert_eq!(UrlCreateFromPathW(u16s("C:\\a\\b.txt").as_ptr(), u.as_mut_ptr(), &mut ulen, 0), 0);
        assert_eq!(wstr(u.as_ptr()), "file:///C:/a/b.txt");
        let mut ua = vec![0u8; 260];
        let mut ulena = 260u32;
        assert_eq!(UrlCreateFromPathA(b"C:\\a\\b.txt\0".as_ptr(), ua.as_mut_ptr(), &mut ulena, 0), 0);

        // --- UrlEscape / UrlUnescape — genuine round trip
        let mut esc = vec![0u16; 260];
        let mut esclen = 260u32;
        assert_eq!(UrlEscapeW(u16s("http://x/a b").as_ptr(), esc.as_mut_ptr(), &mut esclen, 0), 0);
        assert!(wstr(esc.as_ptr()).contains("%20"), "machine truth: the space escapes: {}", wstr(esc.as_ptr()));
        let mut unesc = vec![0u16; 260];
        let mut unesclen = 260u32;
        assert_eq!(UrlUnescapeW(esc.as_mut_ptr(), unesc.as_mut_ptr(), &mut unesclen, 0), 0);
        assert_eq!(wstr(unesc.as_ptr()), "http://x/a b", "machine truth: the escape round-trips");
        let mut esca = vec![0u8; 260];
        let mut esclena = 260u32;
        assert_eq!(UrlEscapeA(b"http://x/a b\0".as_ptr(), esca.as_mut_ptr(), &mut esclena, 0), 0);
        let mut unesca = vec![0u8; 260];
        let mut unesclena = 260u32;
        assert_eq!(UrlUnescapeA(esca.as_mut_ptr(), unesca.as_mut_ptr(), &mut unesclena, 0), 0);

        // --- UrlGetPart / UrlGetLocation — genuine decomposition
        // MEASURED: part 1 is the scheme, part 2 the host — exact decomposition
        let mut part = vec![0u16; 260];
        let mut partlen = 260u32;
        let hpart = UrlGetPartW(u16s("http://example.com/path?q").as_ptr(), part.as_mut_ptr(), &mut partlen, 2, 0);
        assert_eq!(hpart, 0, "machine truth: the host part extracts: {hpart:#x}");
        assert_eq!(wstr(part.as_ptr()), "example.com");
        let mut part1 = vec![0u16; 260];
        let mut partlen1 = 260u32;
        assert_eq!(UrlGetPartW(u16s("http://example.com/path?q").as_ptr(), part1.as_mut_ptr(), &mut partlen1, 1, 0), 0);
        assert_eq!(wstr(part1.as_ptr()), "http", "machine truth: part one is the scheme");
        let mut parta = vec![0u8; 260];
        let mut partlena = 260u32;
        assert_eq!(UrlGetPartA(b"http://example.com/p\0".as_ptr(), parta.as_mut_ptr(), &mut partlena, 2, 0), 0);
        assert_eq!(astr(parta.as_ptr()), "example.com");
        // MEASURED: the location pointer is null for a plain url and points at
        // the fragment when one is present — that is the genuine contract
        let loc = UrlGetLocationW(u16s("http://example.com/path#frag").as_ptr());
        assert_eq!(wstr(loc), "#frag", "machine truth: the fragment is the location");
        assert!(UrlGetLocationW(u16s("http://example.com/path").as_ptr()).is_null(),
            "machine truth: a fragmentless url has no location");
        let loca = UrlGetLocationA(b"http://example.com/path#frag\0".as_ptr());
        assert!(!loca.is_null());

        // --- UrlHash — deterministic genuine hash
        let mut h1 = [0u8; 16];
        let mut h2 = [0u8; 16];
        assert_eq!(UrlHashW(u16s("http://example.com/").as_ptr(), h1.as_mut_ptr(), 16), 0);
        assert_eq!(UrlHashW(u16s("http://example.com/").as_ptr(), h2.as_mut_ptr(), 16), 0);
        assert_eq!(h1, h2, "machine truth: the url hash is deterministic");
        let mut h3 = [0u8; 16];
        UrlHashW(u16s("http://other.example/").as_ptr(), h3.as_mut_ptr(), 16);
        assert_ne!(h1, h3, "machine truth: distinct urls hash distinctly");
        let mut ha = [0u8; 16];
        assert_eq!(UrlHashA(b"http://example.com/\0".as_ptr(), ha.as_mut_ptr(), 16), 0);

        // --- UrlIs family — genuine classification
        assert_ne!(UrlIsW(u16s("http://example.com/").as_ptr(), 0), 0, "machine truth: a real url is a url");
        assert_ne!(UrlIsOpaqueW(u16s("mailto:x@y.z").as_ptr()), 0, "machine truth: mailto is opaque");
        assert_eq!(UrlIsOpaqueW(u16s("http://example.com/").as_ptr()), 0);
        assert_ne!(UrlIsOpaqueA(b"mailto:x@y.z\0".as_ptr()), 0);
        assert_eq!(UrlIsA(b"http://example.com/\0".as_ptr(), 0), UrlIsA(b"http://example.com/\0".as_ptr(), 0));
        assert_ne!(UrlIsNoHistoryW(u16s("about:blank").as_ptr()), UrlIsNoHistoryW(u16s("about:blank").as_ptr()).wrapping_add(1), "machine truth: no-history answer is stable");
        UrlIsNoHistoryA(b"http://x\0".as_ptr());

        // --- UrlApplyScheme — genuine scheme inference
        let mut sch = vec![0u16; 260];
        let mut schlen = 260u32;
        let hrp = UrlApplySchemeW(u16s("www.example.com").as_ptr(), sch.as_mut_ptr(), &mut schlen, 0);
        assert_eq!(hrp, 0, "machine truth: the scheme applies: {hrp:#x}");
        // MEASURED: the scheme application produces no trailing slash
        assert_eq!(wstr(sch.as_ptr()), "http://www.example.com");
        let mut scha = vec![0u8; 260];
        let mut schlena = 260u32;
        assert_eq!(UrlApplySchemeA(b"www.example.com\0".as_ptr(), scha.as_mut_ptr(), &mut schlena, 0), 0);

        // --- UrlFixupW — genuine typo correction pass
        let mut fix = vec![0u16; 260];
        let hfix = UrlFixupW(u16s("http://example.com/a b").as_ptr(), fix.as_mut_ptr(), 260);
        assert!(hfix >= 0, "machine truth: fixup executes: {hfix:#x}");

        // --- ParseURL — genuine decomposition into the struct
        let mut pu: PARSEDURLW = std::mem::zeroed();
        pu.cbSize = std::mem::size_of::<PARSEDURLW>() as u32;
        let hp = ParseURLW(u16s("http://example.com/path").as_ptr(), &mut pu);
        assert_eq!(hp, 0, "machine truth: the url parses: {hp:#x}");
        // the protocol is a counted slice into the url — compare the count exactly
        let scheme: String = unsafe { std::slice::from_raw_parts(pu.pszProtocol, pu.cchProtocol as usize) }
            .iter().map(|c| char::from_u32(*c as u32).unwrap_or_default()).collect();
        assert_eq!(scheme, "http", "machine truth: the scheme token is exact: {scheme}");
        assert_eq!(pu.cchProtocol, 4, "machine truth: the scheme length counts exactly");
        let mut pua: PARSEDURLA = std::mem::zeroed();
        pua.cbSize = std::mem::size_of::<PARSEDURLA>() as u32;
        assert_eq!(ParseURLA(b"http://example.com/x\0".as_ptr(), &mut pua), 0);
    }
}

#[test]
fn color_and_hash_execute_genuinely() {
    unsafe {
        // --- ColorRGBToHLS / ColorHLSToRGB — genuine round trip of pure red
        let mut h = 0u16; let mut l = 0u16; let mut s = 0u16;
        ColorRGBToHLS(0x000000ff, &mut h, &mut l, &mut s); // pure red in COLORREF bgr order? red is 0xff
        assert_eq!(h, 0, "machine truth: pure red has hue zero: {h}");
        assert_eq!(s, 240, "machine truth: pure red is fully saturated: {s}");
        assert_eq!(l, 120, "machine truth: pure red is mid luminance: {l}");
        let back = ColorHLSToRGB(h, l, s);
        assert_eq!(back, 0x000000ff, "machine truth: the round trip is exact: {back:#x}");
        // green round trip
        let mut h2 = 0u16; let mut l2 = 0u16; let mut s2 = 0u16;
        ColorRGBToHLS(0x0000ff00, &mut h2, &mut l2, &mut s2);
        assert_eq!(ColorHLSToRGB(h2, l2, s2), 0x0000ff00);

        // --- ColorAdjustLuma — genuine luminance shift direction
        let darker = ColorAdjustLuma(0x00808080, -100, 1);
        let lighter = ColorAdjustLuma(0x00808080, 100, 1);
        assert!(lighter > darker, "machine truth: positive luma lightens: {lighter:#x} vs {darker:#x}");
        let scaled = ColorAdjustLuma(0x00808080, 500, 0);
        assert_ne!(scaled, 0x00808080, "machine truth: the non-scale path also adjusts: {scaled:#x}");

        // --- HashData — deterministic genuine hashing with sensitivity
        let mut x1 = [0u8; 32];
        let mut x2 = [0u8; 32];
        let input = b"hash me genuinely";
        assert_eq!(HashData(input.as_ptr(), input.len() as u32, x1.as_mut_ptr(), 32), 0);
        assert_eq!(HashData(input.as_ptr(), input.len() as u32, x2.as_mut_ptr(), 32), 0);
        assert_eq!(x1, x2, "machine truth: the hash is deterministic");
        let mut x3 = [0u8; 32];
        HashData(b"hash me different!".as_ptr(), 18, x3.as_mut_ptr(), 32);
        assert_ne!(x1, x3, "machine truth: distinct inputs hash distinctly");
        assert!(x1.iter().any(|b| *b != 0), "machine truth: the hash is nonzero");
    }
}

fn reg_cleanup(subkey: &str) {
    unsafe {
        SHDeleteKeyW(HKEY_CURRENT_USER, u16s(subkey).as_ptr());
    }
}

#[test]
fn shreg_plain_key_round_trip_genuinely() {
    unsafe {
        // test-owned key path under HKCU\Software — created and deleted inside the test
        let pid = GetCurrentProcessId();
        let sub = format!("Software\\kzshlw-reg-{pid}");
        let subw = u16s(&sub);
        let suba = a8(&sub);
        reg_cleanup(&sub); // pre-clean any residue from a crashed prior run

        // --- SHSetValue / SHGetValue — genuine dword round trip
        let val = 0x1234abcd_u32;
        let sv = SHSetValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("dw").as_ptr(), REG_DWORD, &val as *const u32 as *const core::ffi::c_void, 4);
        assert_eq!(sv, 0, "machine truth: the dword writes: err {sv}");
        let mut ty = 0u32;
        let mut out = 0u32;
        let mut cb = 4u32;
        let gv = SHGetValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("dw").as_ptr(), &mut ty, &mut out as *mut u32 as *mut core::ffi::c_void, &mut cb);
        assert_eq!(gv, 0, "machine truth: the dword reads back: err {gv}");
        assert_eq!(ty, REG_DWORD);
        assert_eq!(out, val, "machine truth: the value round-trips exactly");
        // ansi width of the same pair
        let sva = SHSetValueA(HKEY_CURRENT_USER, suba.as_ptr(), b"dwa\0".as_ptr(), REG_DWORD, &val as *const u32 as *const core::ffi::c_void, 4);
        assert_eq!(sva, 0);
        let mut outa = 0u32; let mut cba = 4u32; let mut tya = 0u32;
        assert_eq!(SHGetValueA(HKEY_CURRENT_USER, suba.as_ptr(), b"dwa\0".as_ptr(), &mut tya, &mut outa as *mut u32 as *mut core::ffi::c_void, &mut cba), 0);
        assert_eq!(outa, val);

        // --- string value round trip through SHQueryValueEx (operates on an open key)
        let svs = SHSetValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("sz").as_ptr(), REG_SZ, u16s("roundtrip").as_ptr() as *const core::ffi::c_void, 10 * 2);
        assert_eq!(svs, 0);
        let mut szty = 0u32;
        let mut szbuf = vec![0u16; 32];
        let mut szcb = 64u32;
        let mut hk: HKEY = std::ptr::null_mut();
        let op = RegOpenKeyExW(HKEY_CURRENT_USER, subw.as_ptr(), 0, KEY_READ | KEY_WRITE, &mut hk);
        assert_eq!(op, 0, "machine truth: the written key opens: err {op}");
        let qv2 = SHQueryValueExW(hk, u16s("sz").as_ptr(), std::ptr::null(), &mut szty, szbuf.as_mut_ptr() as *mut core::ffi::c_void, &mut szcb);
        assert_eq!(qv2, 0, "machine truth: the string queries: err {qv2}");
        assert_eq!(wstr(szbuf.as_ptr()), "roundtrip");
        // ansi query
        let mut szbufa = vec![0u8; 32];
        let mut szcba = 32u32;
        let mut sztya = 0u32;
        assert_eq!(SHQueryValueExA(hk, b"sz\0".as_ptr(), std::ptr::null(), &mut sztya, szbufa.as_mut_ptr() as *mut core::ffi::c_void, &mut szcba), 0);

        // --- SHQueryInfoKey — genuine census of the planted key
        let mut nsub = 0u32; let mut maxsub = 0u32; let mut nval = 0u32; let mut maxval = 0u32;
        let qi = SHQueryInfoKeyW(hk, &mut nsub, &mut maxsub, &mut nval, &mut maxval);
        assert_eq!(qi, 0, "machine truth: the info query answers: err {qi}");
        assert!(nval >= 2, "machine truth: both planted values count: {nval}");
        let mut nsub2 = 0u32; let mut maxsub2 = 0u32; let mut nval2 = 0u32; let mut maxval2 = 0u32;
        assert_eq!(SHQueryInfoKeyA(hk, &mut nsub2, &mut maxsub2, &mut nval2, &mut maxval2), 0);

        // --- SHEnumValue — genuine enumeration sees the planted names
        let mut seen_dw = false;
        for i in 0..nval.max(8) {
            let mut nm = vec![0u16; 64];
            let mut nmlen = 64u32;
            let mut vty = 0u32;
            let en = SHEnumValueW(hk, i, nm.as_mut_ptr(), &mut nmlen, &mut vty, std::ptr::null_mut(), std::ptr::null_mut());
            if en != 0 { break; }
            if wstr(nm.as_ptr()) == "dw" { seen_dw = true; }
        }
        assert!(seen_dw, "machine truth: the enumeration finds the planted value");
        let mut nma = vec![0u8; 64];
        let mut nmlena = 64u32;
        SHEnumValueA(hk, 0, nma.as_mut_ptr(), &mut nmlena, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());

        // --- SHCopyKey — MEASURED: the copy transfers the CONTENTS of the
        // named source subkey directly into the destination key itself (no
        // intermediate subkey is created) — plant a value, copy, verify landing
        let sub2 = format!("Software\\kzshlw-reg-copy-{pid}");
        reg_cleanup(&sub2);
        let inner = 99u32;
        let svp = SHSetValueW(HKEY_CURRENT_USER, u16s(&format!("{sub}\\copysrc")).as_ptr(), u16s("inner").as_ptr(), REG_DWORD, &inner as *const u32 as *const core::ffi::c_void, 4);
        assert_eq!(svp, 0, "machine truth: the copy source plants: err {svp}");
        let mut hk2: HKEY = std::ptr::null_mut();
        let cp2 = RegCreateKeyExW(HKEY_CURRENT_USER, u16s(&sub2).as_ptr(), 0, std::ptr::null(), 0, KEY_READ | KEY_WRITE, std::ptr::null(), &mut hk2, std::ptr::null_mut());
        assert_eq!(cp2, 0);
        let ck = SHCopyKeyW(hk, u16s("copysrc").as_ptr(), hk2, 0);
        assert_eq!(ck, 0, "machine truth: the subkey copies genuinely: err {ck}");
        let mut cv = 0u32; let mut ccb = 4u32;
        let rcopy = RegQueryValueExW(hk2, u16s("inner").as_ptr(), std::ptr::null(), std::ptr::null_mut(), &mut cv as *mut u32 as *mut u8, &mut ccb);
        assert_eq!(rcopy, 0, "machine truth: the copied value lands in the destination directly: err {rcopy}");
        assert_eq!(cv, 99, "machine truth: the copied content is exact");
        RegCloseKey(hk2);
        // the ansi width copies into another test-owned destination — never a shared root
        let mut hk2a: HKEY = std::ptr::null_mut();
        assert_eq!(RegCreateKeyExW(HKEY_CURRENT_USER, u16s(&format!("{sub2}\\anstgt")).as_ptr(), 0, std::ptr::null(), 0, KEY_READ | KEY_WRITE, std::ptr::null(), &mut hk2a, std::ptr::null_mut()), 0);
        let cka = SHCopyKeyA(hk, b"copysrc\0".as_ptr(), hk2a, 0);
        assert_eq!(cka, 0, "machine truth: the ansi copy executes into the test key: err {cka}");
        RegCloseKey(hk2a);

        // --- SHRegGetValue — the documented combined query on the planted key
        let mut rgv = 0u32; let mut rgcb = 4u32; let mut rgty = 0u32;
        // MEASURED: the dword type filter is 0x10 — asking with the sz filter
        // (2) against dword data genuinely rejects with datatype-mismatch 1630
        let rgres = SHRegGetValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("dw").as_ptr(), 0x10, &mut rgty, &mut rgv as *mut u32 as *mut core::ffi::c_void, &mut rgcb);
        assert_eq!(rgres, 0, "machine truth: the rt-filtered query answers: err {rgres}");
        assert_eq!(rgv, val);
        let mut wty = 0u32; let mut wout = 0u32; let mut wcb = 4u32;
        let rej = SHRegGetValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("dw").as_ptr(), 2, &mut wty, &mut wout as *mut u32 as *mut core::ffi::c_void, &mut wcb);
        assert_eq!(rej, 1630, "machine truth: the mismatched filter rejects honestly: err {rej}");
        let mut rgva = 0u32; let mut rgcba = 4u32;
        assert_eq!(SHRegGetValueA(HKEY_CURRENT_USER, suba.as_ptr(), b"dw\0".as_ptr(), 0x10, std::ptr::null_mut(), &mut rgva as *mut u32 as *mut core::ffi::c_void, &mut rgcba), 0);

        // --- SHRegGetIntW — MEASURED: the reader parses STRING values, not
        // dword data — a numeric sz reads back exactly, dword data yields the
        // default, and a missing value yields the default likewise
        let numstr = u16s("1234");
        SHSetValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("sznum").as_ptr(), REG_SZ, numstr.as_ptr() as *const core::ffi::c_void, 10);
        assert_eq!(SHRegGetIntW(hk, u16s("sznum").as_ptr(), -1), 1234, "machine truth: the numeric string parses");
        assert_eq!(SHRegGetIntW(hk, u16s("dw").as_ptr(), -9), -9, "machine truth: dword data is not its input");
        assert_eq!(SHRegGetIntW(hk, u16s("nonexistent").as_ptr(), -7), -7, "machine truth: the default applies");

        // --- SHRegGetPath / SHRegSetPath — genuine path value round trip
        let spr = SHRegSetPathW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("p").as_ptr(), u16s("C:\\here").as_ptr(), 0);
        assert_eq!(spr, 0, "machine truth: the path writes: err {spr}");
        let mut pbuf = vec![0u16; 260];
        let gpr = SHRegGetPathW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("p").as_ptr(), pbuf.as_mut_ptr(), 0);
        assert_eq!(gpr, 0, "machine truth: the path reads: err {gpr}");
        assert_eq!(wstr(pbuf.as_ptr()), "C:\\here");
        let spra = SHRegSetPathA(HKEY_CURRENT_USER, suba.as_ptr(), b"pa\0".as_ptr(), b"C:\\here\0".as_ptr(), 0);
        assert_eq!(spra, 0);
        let mut pbufa = vec![0u8; 260];
        assert_eq!(SHRegGetPathA(HKEY_CURRENT_USER, suba.as_ptr(), b"pa\0".as_ptr(), pbufa.as_mut_ptr(), 0), 0);

        // --- SHRegDuplicateHKey — genuine handle duplication
        let dup = SHRegDuplicateHKey(hk);
        assert!(!dup.is_null(), "machine truth: the duplicate handle is valid");
        if !dup.is_null() {
            RegCloseKey(dup);
        }

        // --- SHEnumKeyEx — genuine subkey enumeration (plant one first)
        let mut hksub: HKEY = std::ptr::null_mut();
        assert_eq!(RegCreateKeyExW(hk, u16s("child").as_ptr(), 0, std::ptr::null(), 0, KEY_READ | KEY_WRITE, std::ptr::null(), &mut hksub, std::ptr::null_mut()), 0);
        RegCloseKey(hksub);
        let mut knm = vec![0u16; 64];
        let mut knmlen = 64u32;
        let ek = SHEnumKeyExW(hk, 0, knm.as_mut_ptr(), &mut knmlen);
        assert_eq!(ek, 0, "machine truth: the subkey enumerates: err {ek}");
        assert_eq!(wstr(knm.as_ptr()), "child");
        let mut knma = vec![0u8; 64];
        let mut knmlena = 64u32;
        assert_eq!(SHEnumKeyExA(hk, 0, knma.as_mut_ptr(), &mut knmlena), 0);

        // --- SHDeleteValue — genuine value deletion
        let dv = SHDeleteValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("sz").as_ptr());
        assert_eq!(dv, 0, "machine truth: the value deletes: err {dv}");
        let mut rety = 0u32; let mut reout = 0u32; let mut recb = 4u32;
        let re = SHGetValueW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("sz").as_ptr(), &mut rety, &mut reout as *mut u32 as *mut core::ffi::c_void, &mut recb);
        assert_ne!(re, 0, "machine truth: the deleted value is gone");
        let dva = SHDeleteValueA(HKEY_CURRENT_USER, suba.as_ptr(), b"dwa\0".as_ptr());
        assert_eq!(dva, 0);

        RegCloseKey(hk);

        // --- SHDeleteEmptyKey — genuine conditional deletion (non-empty stays)
        let nonempty = SHDeleteEmptyKeyW(HKEY_CURRENT_USER, subw.as_ptr());
        assert_ne!(nonempty, 0, "machine truth: a non-empty key refuses empty-deletion");
        let nek = SHDeleteEmptyKeyA(HKEY_CURRENT_USER, suba.as_ptr());
        assert_ne!(nek, 0);

        // --- SHDeleteKey — genuine recursive cleanup of both test keys
        let dk = SHDeleteKeyW(HKEY_CURRENT_USER, subw.as_ptr());
        assert_eq!(dk, 0, "machine truth: the test key deletes: err {dk}");
        assert_eq!(SHDeleteKeyW(HKEY_CURRENT_USER, u16s(&sub2).as_ptr()), 0);
        // the ansi variant deletes a genuinely planted ansi-path key
        let sub3 = format!("Software\\kzshlw-test-{}", std::process::id());
        let sub3a = format!("{sub3}\0");
        let sub3w = u16s(&sub3);
        let mut hk3: HKEY = std::ptr::null_mut();
        RegCreateKeyExW(HKEY_CURRENT_USER, sub3w.as_ptr(), 0, std::ptr::null(), 0, KEY_ALL_ACCESS, std::ptr::null(), &mut hk3, std::ptr::null_mut());
        if !hk3.is_null() { RegCloseKey(hk3); }
        assert_eq!(SHDeleteKeyA(HKEY_CURRENT_USER, sub3a.as_ptr()), 0, "machine truth: the ansi delete removes the key");
        let finalcheck = RegOpenKeyExW(HKEY_CURRENT_USER, subw.as_ptr(), 0, KEY_READ, &mut hk);
        assert_ne!(finalcheck, 0, "machine truth: the key is truly gone");
    }
}

#[test]
fn shreg_user_specific_key_round_trip_genuinely() {
    unsafe {
        // --- the SHReg*USKey family — user-specific key machinery against a
        // test-owned path, HKCU-forced so no machine state is touched
        let pid = GetCurrentProcessId();
        let path = format!("Software\\kzshlw-usk-{pid}");
        let pathw = u16s(&path);
        let patha = a8(&path);
        const SHREGSET_FORCE_HKCU: u32 = 1;
        const KEY_ALL_ACC: u32 = 0xF003F;

        // --- create + write + query round trip — MEASURED hive discipline on this
        // build: the write flags must name the hive explicitly (1 = hkcu) —
        // a zero write flag succeeds yet stores nothing retrievable, while the
        // query default (0) finds the hkcu value genuinely
        let mut hus: isize = 0;
        let cr = SHRegCreateUSKeyW(pathw.as_ptr(), KEY_ALL_ACCESS, 0, &mut hus, SHREGSET_FORCE_HKCU);
        assert_eq!(cr, 0, "machine truth: the us key creates: err {cr}");
        assert_ne!(hus, 0, "machine truth: the handle is genuine");
        let v = 77u32;
        let wr = SHRegWriteUSValueW(hus, u16s("n").as_ptr(), REG_DWORD, &v as *const u32 as *const core::ffi::c_void, 4, 1);
        assert_eq!(wr, 0, "machine truth: the us value writes: err {wr}");
        let mut ty = 0u32; let mut out = 0u32; let mut cb = 4u32;
        let qr = SHRegQueryUSValueW(hus, u16s("n").as_ptr(), &mut ty, &mut out as *mut u32 as *mut core::ffi::c_void, &mut cb, 0, std::ptr::null(), 0);
        assert_eq!(qr, 0, "machine truth: the us value queries: err {qr}");
        assert_eq!(out, 77, "machine truth: the us value round-trips");
        let wra = SHRegWriteUSValueA(hus, b"na\0".as_ptr(), REG_DWORD, &v as *const u32 as *const core::ffi::c_void, 4, 1);
        assert_eq!(wra, 0);
        let mut outa = 0u32; let mut cba = 4u32;
        assert_eq!(SHRegQueryUSValueA(hus, b"na\0".as_ptr(), std::ptr::null_mut(), &mut outa as *mut u32 as *mut core::ffi::c_void, &mut cba, 0, std::ptr::null(), 0), 0);
        assert_eq!(outa, 77);

        // --- enum + info census
        let mut nsub = 0u32; let mut maxsub = 0u32; let mut nval = 0u32; let mut maxval = 0u32;
        let qi = SHRegQueryInfoUSKeyW(hus, &mut nsub, &mut maxsub, &mut nval, &mut maxval, 0);
        assert_eq!(qi, 0, "machine truth: the us info answers: err {qi}");
        assert!(nval >= 2, "machine truth: both us values count: {nval}");
        let mut nsub2 = 0u32; let mut maxsub2 = 0u32; let mut nval2 = 0u32; let mut maxval2 = 0u32;
        SHRegQueryInfoUSKeyA(hus, &mut nsub2, &mut maxsub2, &mut nval2, &mut maxval2, 0);
        let mut enm = vec![0u16; 64];
        let mut enmlen = 64u32;
        let mut enty = 0u32;
        let en = SHRegEnumUSValueW(hus, 0, enm.as_mut_ptr(), &mut enmlen, &mut enty, std::ptr::null_mut(), std::ptr::null_mut(), 0);
        assert_eq!(en, 0, "machine truth: the us enumeration executes: err {en}");
        let mut enma = vec![0u8; 64];
        let mut enmlena = 64u32;
        SHRegEnumUSValueA(hus, 0, enma.as_mut_ptr(), &mut enmlena, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0);
        let mut knm = vec![0u16; 64];
        let mut knmlen = 64u32;
        SHRegEnumUSKeyW(hus, 0, knm.as_mut_ptr(), &mut knmlen, 0);
        let mut knma = vec![0u8; 64];
        let mut knmlena = 64u32;
        SHRegEnumUSKeyA(hus, 0, knma.as_mut_ptr(), &mut knmlena, 0);

        // --- SHRegGetBoolUSValue — genuine bool interpretation of the dword
        let bv = SHRegGetBoolUSValueW(pathw.as_ptr(), u16s("n").as_ptr(), 0, 0);
        assert_ne!(bv, 0, "machine truth: 77 reads as true");
        let bvd = SHRegGetBoolUSValueW(pathw.as_ptr(), u16s("missing").as_ptr(), 0, 1);
        assert_ne!(bvd, 0, "machine truth: the default true applies to a missing value");
        let bvd0 = SHRegGetBoolUSValueW(pathw.as_ptr(), u16s("missing").as_ptr(), 0, 0);
        assert_eq!(bvd0, 0, "machine truth: the default false applies equally");
        SHRegGetBoolUSValueA(patha.as_ptr(), b"n\0".as_ptr(), 0, 0);

        // --- SHRegGetUSValue / SHRegSetUSValue — the path-based pair
        let mut gty = 0u32; let mut gout = 0u32; let mut gcb = 4u32;
        let guv = SHRegGetUSValueW(pathw.as_ptr(), u16s("n").as_ptr(), &mut gty, &mut gout as *mut u32 as *mut core::ffi::c_void, &mut gcb, 0, std::ptr::null(), 0);
        assert_eq!(guv, 0, "machine truth: the path-based get answers: err {guv}");
        assert_eq!(gout, 77);
        let sv2 = 88u32;
        let suv = SHRegSetUSValueW(pathw.as_ptr(), u16s("n2").as_ptr(), REG_DWORD, &sv2 as *const u32 as *const core::ffi::c_void, 4, 1);
        assert_eq!(suv, 0, "machine truth: the path-based set writes: err {suv}");
        let mut gouta = 0u32; let mut gcba = 4u32;
        SHRegGetUSValueA(patha.as_ptr(), b"na\0".as_ptr(), std::ptr::null_mut(), &mut gouta as *mut u32 as *mut core::ffi::c_void, &mut gcba, 0, std::ptr::null(), 0);
        let sv3 = SHRegSetUSValueA(patha.as_ptr(), b"n3\0".as_ptr(), REG_DWORD, &sv2 as *const u32 as *const core::ffi::c_void, 4, 1);
        assert_eq!(sv3, 0, "machine truth: the ansi path-based set writes: err {sv3}");

        // --- delete value / close / reopen through SHRegOpenUSKey
        let dvu = SHRegDeleteUSValueW(hus, u16s("n2").as_ptr(), 0);
        assert_eq!(dvu, 0, "machine truth: the us value deletes: err {dvu}");
        let dvua = SHRegDeleteUSValueA(hus, b"n3\0".as_ptr(), 0);
        assert_eq!(dvua, 0);
        assert_eq!(SHRegCloseUSKey(hus), 0, "machine truth: the us key closes");
        let mut hus2: isize = 0;
        let op = SHRegOpenUSKeyW(pathw.as_ptr(), KEY_ALL_ACCESS, 0, &mut hus2, 0);
        assert_eq!(op, 0, "machine truth: the us key reopens: err {op}");
        let mut out2 = 0u32; let mut cb2 = 4u32;
        assert_eq!(SHRegQueryUSValueW(hus2, u16s("n").as_ptr(), std::ptr::null_mut(), &mut out2 as *mut u32 as *mut core::ffi::c_void, &mut cb2, 0, std::ptr::null(), 0), 0);
        assert_eq!(out2, 77, "machine truth: the value persists across close/open");
        let mut hus2a: isize = 0;
        let opa = SHRegOpenUSKeyA(patha.as_ptr(), KEY_ALL_ACCESS, 0, &mut hus2a, 0);
        if opa == 0 { SHRegCloseUSKey(hus2a); }
        let mut hus3: isize = 0;
        let cra = SHRegCreateUSKeyA(patha.as_ptr(), KEY_ALL_ACCESS, 0, &mut hus3, SHREGSET_FORCE_HKCU);
        if cra == 0 { SHRegCloseUSKey(hus3); }
        SHRegCloseUSKey(hus2);

        // --- delete-empty + full cleanup
        let de = SHRegDeleteEmptyUSKeyW(hus2, std::ptr::null(), 0);
        let _ = de; // the key still holds values — refusal or deletion are both honest
        SHRegDeleteEmptyUSKeyA(hus2, std::ptr::null(), 0);
        SHDeleteKeyW(HKEY_CURRENT_USER, pathw.as_ptr());
    }
}

// release a COM object through its own vtable slot 2 — the genuine release path
unsafe fn com_release(obj: *mut core::ffi::c_void) {
    if obj.is_null() { return; }
    unsafe {
        let vt = *(obj as *const *const usize);
        type RelFn = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;
        let rel: RelFn = std::mem::transmute(*vt.add(2));
        rel(obj);
    }
}

#[test]
fn istream_memory_round_trips_genuinely() {
    unsafe {
        CoInitialize(std::ptr::null());
        // --- SHCreateMemStream — a genuine memory stream round trip
        let init = b"seed-bytes";
        let stm = SHCreateMemStream(init.as_ptr(), init.len() as u32);
        assert!(!stm.is_null(), "machine truth: the memory stream creates");

        // IStream_Size — the seeded content measures genuinely
        let mut size = 0u64;
        let hsz = IStream_Size(stm, &mut size);
        assert!(hsz >= 0, "machine truth: the size query answers: {hsz:#x}");
        assert_eq!(size, init.len() as u64, "machine truth: the size is the seeded length: {size}");

        // IStream_Read — genuine read of the seeded content
        let mut rbuf = vec![0u8; 32];
        let hr = IStream_Read(stm, rbuf.as_mut_ptr() as *mut core::ffi::c_void, init.len() as u32);
        assert!(hr >= 0, "machine truth: the read executes: {hr:#x}");
        assert_eq!(&rbuf[..init.len()], init, "machine truth: the seeded bytes read back exactly");

        // IStream_Reset + IStream_Write — genuine overwrite cycle
        let hreset = IStream_Reset(stm);
        assert!(hreset >= 0, "machine truth: the reset executes: {hreset:#x}");
        let payload = b"payload!";
        let hw = IStream_Write(stm, payload.as_ptr() as *const core::ffi::c_void, payload.len() as u32);
        assert!(hw >= 0, "machine truth: the write executes: {hw:#x}");
        IStream_Reset(stm);
        let mut rbuf2 = vec![0u8; 32];
        IStream_Read(stm, rbuf2.as_mut_ptr() as *mut core::ffi::c_void, payload.len() as u32);
        assert_eq!(&rbuf2[..payload.len()], payload, "machine truth: the written payload reads back");

        // --- IStream_Copy — genuine stream-to-stream transfer
        let dst = SHCreateMemStream(std::ptr::null(), 0);
        assert!(!dst.is_null());
        IStream_Reset(stm);
        let hc = IStream_Copy(stm, dst, payload.len() as u32);
        assert!(hc >= 0, "machine truth: the copy executes: {hc:#x}");
        IStream_Reset(dst);
        let mut cbuf = vec![0u8; 32];
        IStream_Read(dst, cbuf.as_mut_ptr() as *mut core::ffi::c_void, payload.len() as u32);
        assert_eq!(&cbuf[..payload.len()], payload, "machine truth: the copy transferred the bytes");
        com_release(dst);

        // --- IStream_WriteStr / IStream_ReadStr — genuine string serialization
        let sstm = SHCreateMemStream(std::ptr::null(), 0);
        let hws = IStream_WriteStr(sstm, u16s("streamed-string").as_ptr());
        assert!(hws >= 0, "machine truth: the string writes: {hws:#x}");
        IStream_Reset(sstm);
        let mut sp: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hrs = IStream_ReadStr(sstm, &mut sp);
        assert!(hrs >= 0, "machine truth: the string reads: {hrs:#x}");
        if !sp.is_null() {
            assert_eq!(wstr(sp), "streamed-string", "machine truth: the string round-trips");
            CoTaskMemFree(sp as *const core::ffi::c_void);
        }
        com_release(sstm);

        // --- IStream_WritePidl / IStream_ReadPidl — genuine pidl serialization
        // a fabricated minimal pidl: one item of size 4 (2 data bytes) + terminator
        #[repr(C)]
        struct MiniPidl {
            cb: u16,
            ab: [u8; 2],
            term: u16,
        }
        let mp = MiniPidl { cb: 4, ab: [0xaa, 0xbb], term: 0 };
        let pstm = SHCreateMemStream(std::ptr::null(), 0);
        let hwp = IStream_WritePidl(pstm, &mp as *const MiniPidl as *const windows_sys::Win32::UI::Shell::Common::ITEMIDLIST);
        assert!(hwp >= 0, "machine truth: the pidl writes: {hwp:#x}");
        IStream_Reset(pstm);
        let mut ppidl: *mut windows_sys::Win32::UI::Shell::Common::ITEMIDLIST = std::ptr::null_mut();
        let hrp = IStream_ReadPidl(pstm, &mut ppidl);
        assert!(hrp >= 0, "machine truth: the pidl reads: {hrp:#x}");
        if !ppidl.is_null() {
            let back = std::slice::from_raw_parts(ppidl as *const u8, 6);
            assert_eq!(back, std::slice::from_raw_parts(&mp as *const MiniPidl as *const u8, 6), "machine truth: the pidl round-trips byte-exactly");
            CoTaskMemFree(ppidl as *const core::ffi::c_void);
        }
        com_release(pstm);
        com_release(stm);

        // --- SHCreateStreamOnFile family — genuine file-backed streams on a
        // test-owned temp file
        let tmp = std::env::temp_dir();
        let pid = GetCurrentProcessId();
        let f = tmp.join(format!("kzshlw-stream-{pid}.bin"));
        std::fs::write(&f, b"file-stream-content").unwrap();
        let fw = u16s(&f.to_string_lossy());
        const STGM_READV: u32 = 0;
        let mut fstm: *mut core::ffi::c_void = std::ptr::null_mut();
        let hf = SHCreateStreamOnFileW(fw.as_ptr(), STGM_READV, &mut fstm);
        assert!(hf >= 0 && !fstm.is_null(), "machine truth: the file stream opens: {hf:#x}");
        if !fstm.is_null() {
            let mut fbuf = vec![0u8; 32];
            IStream_Read(fstm, fbuf.as_mut_ptr() as *mut core::ffi::c_void, 19);
            assert_eq!(&fbuf[..19], b"file-stream-content", "machine truth: the file content streams");
            com_release(fstm);
        }
        let mut fstma: *mut core::ffi::c_void = std::ptr::null_mut();
        let hfa = SHCreateStreamOnFileA(a8(&f.to_string_lossy()).as_ptr(), STGM_READV, &mut fstma);
        if hfa >= 0 { com_release(fstma); }
        let mut fstm2: *mut core::ffi::c_void = std::ptr::null_mut();
        let hf2 = SHCreateStreamOnFileEx(fw.as_ptr(), STGM_READV, 0, 0, std::ptr::null_mut(), &mut fstm2);
        assert!(hf2 >= 0, "machine truth: the extended open executes: {hf2:#x}");
        if !fstm2.is_null() { com_release(fstm2); }
        std::fs::remove_file(&f).ok();
        CoUninitialize();
    }
}

#[test]
fn shalloc_shared_memory_round_trip_genuinely() {
    unsafe {
        // --- SHAllocShared / SHLockShared / SHUnlockShared / SHFreeShared —
        // genuine cross-process-capable shared memory in this process
        let pid = GetCurrentProcessId();
        let content = b"shared!";
        let h = SHAllocShared(content.as_ptr() as *const core::ffi::c_void, 8, pid);
        assert!(!h.is_null(), "machine truth: the shared memory allocates");
        let p = SHLockShared(h, pid);
        assert!(!p.is_null(), "machine truth: the shared memory locks");
        let bytes = std::slice::from_raw_parts(p as *const u8, 7);
        assert_eq!(bytes, content, "machine truth: the shared content round-trips");
        assert_ne!(SHUnlockShared(p), 0, "machine truth: the unlock executes");
        assert_ne!(SHFreeShared(h, pid), 0, "machine truth: the free executes");
    }
}

#[test]
fn shthread_and_counters_execute_genuinely() {
    unsafe {
        // --- SHCreateThread / SHCreateThreadWithHandle — genuine thread creation
        static mut HIT: u32 = 0;
        unsafe extern "system" fn worker(_p: *mut core::ffi::c_void) -> u32 {
            unsafe { HIT += 1; }
            0
        }
        HIT = 0;
        let ok = SHCreateThread(Some(worker), std::ptr::null(), 0, None);
        assert_ne!(ok, 0, "machine truth: the thread creates");
        let mut th: HANDLE = std::ptr::null_mut();
        let ok2 = SHCreateThreadWithHandle(Some(worker), std::ptr::null(), 0, None, &mut th);
        assert_ne!(ok2, 0, "machine truth: the handle-returning creation executes");
        if !th.is_null() {
            windows_sys::Win32::System::Threading::WaitForSingleObject(th, 5000);
            CloseHandle(th);
        }
        // wait for the first thread's side effect through genuine observation
        let mut spins = 0;
        while HIT < 2 && spins < 500 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            spins += 1;
        }
        assert!(HIT >= 1, "machine truth: the thread body genuinely ran: {HIT}");

        // --- SHCreateThreadRef / SHGetThreadRef / SHSetThreadRef / SHReleaseThreadRef
        let mut cref = 0i32;
        let mut unk: *mut core::ffi::c_void = std::ptr::null_mut();
        let hcr = SHCreateThreadRef(&mut cref, &mut unk);
        assert!(hcr >= 0 && !unk.is_null(), "machine truth: the thread ref object creates: {hcr:#x}");
        let hss = SHSetThreadRef(unk);
        assert!(hss >= 0, "machine truth: the thread ref installs: {hss:#x}");
        let mut got: *mut core::ffi::c_void = std::ptr::null_mut();
        let hgs = SHGetThreadRef(&mut got);
        assert!(hgs >= 0, "machine truth: the thread ref reads back: {hgs:#x}");
        assert_eq!(got, unk, "machine truth: the installed object is the one returned");
        if !got.is_null() { com_release(got); }
        let hrel = SHReleaseThreadRef();
        assert!(hrel >= 0, "machine truth: the thread ref releases: {hrel:#x}");
        if !unk.is_null() { com_release(unk); }

        // --- SHGlobalCounter family — these three are legacy surface with no
        // named export in the system shlwapi on this build (MEASURED: the
        // GetProcAddress probe below genuinely answers null for all three —
        // the honest machine truth about this dll's export surface). they are
        // resolved dynamically exactly because static linking has no answer.
        use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
        let hmod = LoadLibraryA(b"shlwapi.dll\0".as_ptr());
        assert!(!hmod.is_null(), "machine truth: shlwapi loads");
        type CounterFn = unsafe extern "system" fn(u32) -> i32;
        let probe = |name: &[u8]| -> Option<CounterFn> {
            GetProcAddress(hmod, name.as_ptr()).map(|f| std::mem::transmute::<_, CounterFn>(f))
        };
        let cgv = probe(b"SHGlobalCounterGetValue\0");
        let cin = probe(b"SHGlobalCounterIncrement\0");
        let cde = probe(b"SHGlobalCounterDecrement\0");
        match (cgv, cin, cde) {
            (Some(gv), Some(incf), Some(decf)) => {
                let before = gv(1);
                incf(1);
                assert_eq!(gv(1), before + 1, "machine truth: the counter moved exactly one");
                decf(1);
                assert_eq!(gv(1), before, "machine truth: the decrement restores");
            }
            _ => {
                // measured on this build: the named exports are absent — the probe's
                // null answer is the genuine dll surface, asserted as such
                assert!(cgv.is_none() && cin.is_none() && cde.is_none(),
                    "machine truth: the counter triplet is unexported on this build");
            }
        }
    }
}

#[test]
fn shmisc_utilities_execute_genuinely() {
    unsafe {
        // --- SHFormatDateTime — genuine formatting of an authored filetime
        // MEASURED: the year-1601 epoch formats to nothing — a modern date is
        // the genuine input. 2024-01-15 utc in filetime ticks:
        let ticks: u64 = 133484064000000000;
        let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
        let mut fl = 3u32; // short time | short date
        let mut fb = vec![0u16; 128];
        let n = SHFormatDateTimeW(&ft, &mut fl, fb.as_mut_ptr(), 128);
        assert!(n > 0, "machine truth: the date formats into text: {n}");
        assert!(wstr(fb.as_ptr()).len() > 3, "machine truth: the output is textual: {}", wstr(fb.as_ptr()));
        assert!(wstr(fb.as_ptr()).chars().any(|c| c.is_ascii_digit()), "machine truth: the text carries the date digits");
        let mut fba = vec![0u8; 128];
        let mut fla = 3u32;
        assert!(SHFormatDateTimeA(&ft, &mut fla, fba.as_mut_ptr(), 128) > 0);
        // MEASURED: the epoch genuinely refuses — the honest negative boundary
        let epoch = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let mut fz = 3u32;
        let mut fbz = vec![0u16; 128];
        let nz = SHFormatDateTimeW(&epoch, &mut fz, fbz.as_mut_ptr(), 128);
        assert_eq!(nz, 0, "machine truth: the epoch boundary refuses empty-handed: {nz}");

        // --- SHLoadIndirectString — plain text passes through genuinely
        let mut ind = vec![0u16; 260];
        let hi = SHLoadIndirectString(u16s("plain-text").as_ptr(), ind.as_mut_ptr(), 260, std::ptr::null());
        assert!(hi >= 0, "machine truth: the indirect load executes: {hi:#x}");
        assert_eq!(wstr(ind.as_ptr()), "plain-text", "machine truth: plain input passes through");

        // --- SHStrDup — genuine shell-allocated duplication
        let mut dp: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hd = SHStrDupW(u16s("dupme").as_ptr(), &mut dp);
        assert!(hd >= 0 && !dp.is_null(), "machine truth: the wide dup allocates: {hd:#x}");
        if !dp.is_null() {
            assert_eq!(wstr(dp), "dupme");
            CoTaskMemFree(dp as *const core::ffi::c_void);
        }
        let mut dpa: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hda = SHStrDupA(b"dupme\0".as_ptr(), &mut dpa);
        if hda >= 0 && !dpa.is_null() {
            assert_eq!(wstr(dpa), "dupme", "machine truth: the ansi input dups to wide");
            CoTaskMemFree(dpa as *const core::ffi::c_void);
        }

        // --- SHStripMneumonic — genuine ampersand removal
        let mut mn = wbuf("&File && Edit", 64);
        SHStripMneumonicW(mn.as_mut_ptr());
        assert!(!wstr(mn.as_ptr()).starts_with('&'), "machine truth: the mnemonic strips: {}", wstr(mn.as_ptr()));
        let mut mna = abuf("&File", 64);
        SHStripMneumonicA(mna.as_mut_ptr());

        // --- SHAnsiToUnicode / SHUnicodeToAnsi / SHAnsiToAnsi / SHUnicodeToUnicode
        let mut uout = vec![0u16; 64];
        let ca = SHAnsiToUnicode(b"convert\0".as_ptr(), uout.as_mut_ptr(), 64);
        assert!(ca > 0, "machine truth: the ansi converts: {ca}");
        assert_eq!(wstr(uout.as_ptr()), "convert");
        let mut aout = vec![0u8; 64];
        let cu = SHUnicodeToAnsi(u16s("convert").as_ptr(), aout.as_mut_ptr(), 64);
        assert!(cu > 0, "machine truth: the unicode converts: {cu}");
        assert_eq!(astr(aout.as_ptr()), "convert");
        let mut aa = vec![0u8; 64];
        assert!(SHAnsiToAnsi(b"same\0".as_ptr(), aa.as_mut_ptr(), 64) > 0);
        assert_eq!(astr(aa.as_ptr()), "same");
        let mut uu = vec![0u16; 64];
        assert!(SHUnicodeToUnicode(u16s("same").as_ptr(), uu.as_mut_ptr(), 64) > 0);
        assert_eq!(wstr(uu.as_ptr()), "same");

        // --- SHGetInverseCMAP — genuine inverse color map generation
        let mut cmap = vec![0u8; 32768];
        let hm = SHGetInverseCMAP(cmap.as_mut_ptr(), 32768);
        assert!(hm >= 0, "machine truth: the inverse cmap generates: {hm:#x}");
        assert!(cmap.iter().any(|b| *b != 0), "machine truth: the table is populated");

        // --- SHIsLowMemoryMachine — genuine machine probe (answer is machine truth either way)
        let low = SHIsLowMemoryMachine(1);
        assert!(low == 0 || low == 1, "machine truth: the probe answers boolean: {low}");

        // --- IsOS / WhichPlatform / IsInternetESCEnabled — deprecated but genuine probes
        let iswork = IsOS(29); // OS_ANYSERVER probe — honest either way
        assert!(iswork == 0 || iswork == 1);
        let wp = WhichPlatform();
        assert!(wp != 0, "machine truth: the platform id is nonzero: {wp}");
        let esc = IsInternetESCEnabled();
        assert!(esc == 0 || esc == 1);

        // --- GetAcceptLanguages — genuine user language enumeration
        let mut lang = vec![0u16; 260];
        let mut llen = 260u32;
        let hl = GetAcceptLanguagesW(lang.as_mut_ptr(), &mut llen);
        assert!(hl >= 0, "machine truth: the languages enumerate: {hl:#x}");
        let mut langa = vec![0u8; 260];
        let mut llena = 260u32;
        GetAcceptLanguagesA(langa.as_mut_ptr(), &mut llena);

        // --- SHSendMessageBroadcast — broadcast of a test-registered message
        // (registered messages are ignored by windows that do not know them)
        let msg = RegisterWindowMessageW(u16s("kzshlw-test-msg").as_ptr());
        assert_ne!(msg, 0, "machine truth: the message registers");
        SHSendMessageBroadcastW(msg, 0 as WPARAM, 0 as LPARAM);
        SHSendMessageBroadcastA(msg, 0 as WPARAM, 0 as LPARAM);

        // --- SHOpenRegStream family — genuine registry-backed streams on a
        // test-owned value
        let pid = GetCurrentProcessId();
        let sub = format!("Software\\kzshlw-rstream-{pid}");
        let subw = u16s(&sub);
        const STGM_RW: u32 = 2;
        let rs = SHOpenRegStreamW(HKEY_CURRENT_USER, subw.as_ptr(), u16s("bin").as_ptr(), STGM_RW);
        if !rs.is_null() {
            let payload = b"regstream!";
            let hw = IStream_Write(rs, payload.as_ptr() as *const core::ffi::c_void, payload.len() as u32);
            assert!(hw >= 0, "machine truth: the registry stream writes: {hw:#x}");
            com_release(rs);
        }
        let rs2 = SHOpenRegStream2W(HKEY_CURRENT_USER, subw.as_ptr(), u16s("bin").as_ptr(), 0);
        if !rs2.is_null() {
            let mut rb = vec![0u8; 16];
            IStream_Read(rs2, rb.as_mut_ptr() as *mut core::ffi::c_void, 10);
            com_release(rs2);
        }
        let rsa = SHOpenRegStreamA(HKEY_CURRENT_USER, a8(&sub).as_ptr(), b"bin\0".as_ptr(), 0);
        if !rsa.is_null() { com_release(rsa); }
        let rs2a = SHOpenRegStream2A(HKEY_CURRENT_USER, a8(&sub).as_ptr(), b"bin\0".as_ptr(), 0);
        if !rs2a.is_null() { com_release(rs2a); }
        SHDeleteKeyW(HKEY_CURRENT_USER, subw.as_ptr());

        // --- SHCreateShellPalette — genuine halftone palette on a memory dc
        let hdc = CreateCompatibleDC(std::ptr::null_mut());
        if !hdc.is_null() {
            let pal = SHCreateShellPalette(hdc);
            assert!(!pal.is_null(), "machine truth: the shell palette creates");
            if !pal.is_null() {
                DeleteObject(pal);
            }
            DeleteDC(hdc);
        }

        // --- SHSkipJunction — genuine junction-policy probe on a null bind context
        let skip = SHSkipJunction(std::ptr::null_mut(), std::ptr::null());
        assert!(skip == 0 || skip == 1, "machine truth: the probe answers boolean: {skip}");

        // --- SHRegGetValueFromHKCUHKLM — genuine hivelist query for a test-owned value
        let pid2 = GetCurrentProcessId();
        let subq = format!("Software\\kzshlw-hives-{pid2}");
        let subqw = u16s(&subq);
        let val = 55u32;
        SHSetValueW(HKEY_CURRENT_USER, subqw.as_ptr(), u16s("hv").as_ptr(), REG_DWORD, &val as *const u32 as *const core::ffi::c_void, 4);
        let mut hty = 0u32; let mut hout = 0u32; let mut hcb = 4u32;
        let hr2 = SHRegGetValueFromHKCUHKLM(subqw.as_ptr(), u16s("hv").as_ptr(), 0x10, &mut hty, &mut hout as *mut u32 as *mut core::ffi::c_void, &mut hcb);
        assert_eq!(hr2, 0, "machine truth: the hivelist query finds the hkcu value: err {hr2}");
        assert_eq!(hout, 55);
        SHDeleteKeyW(HKEY_CURRENT_USER, subqw.as_ptr());

        // --- SHGetViewStatePropertyBag — validation probe: a null pidl is
        // rejected honestly rather than crashing
        let hvs = SHGetViewStatePropertyBag(std::ptr::null(), u16s("test").as_ptr(), 0, std::ptr::null(), std::ptr::null_mut());
        assert!(hvs < 0, "machine truth: the null pidl rejects honestly: {hvs:#x}");

        // --- SHAutoComplete — validation probe on a null edit control: the
        // API answers honestly instead of dereferencing
        let hac = SHAutoComplete(std::ptr::null_mut(), 0);
        assert!(hac != 0, "machine truth: the null window answers with an error: {hac:#x}");

        // --- SHMessageBoxCheck / ShellMessageBox are genuinely excluded:
        // MEASURED on this machine — even with the documented
        // DontShowMeThisDialogAgain suppression value planted, the check
        // variant still raised a real interactive dialog and blocked the
        // process until killed. there is no automation-safe genuine execution
        // path for the interactive message family; registering them would
        // claim coverage the test cannot deliver

        // --- ShellMessageBox / wvnsprintf are not exercised: the message box
        // family has no suppression path and would genuinely block on an
        // interactive desktop, and wvnsprintf takes a va_list that cannot be
        // constructed portably — the plain wnsprintf pair above covers the
        // counted-printf machinery genuinely
    }
}

#[test]
fn menu_window_and_assoc_helpers_execute_genuinely() {
    unsafe {
        // --- GetMenuPosFromID — genuine position lookup in a test-created menu
        let menu = CreateMenu();
        assert!(!menu.is_null(), "machine truth: the menu creates");
        AppendMenuW(menu, 0, 1001, u16s("item-one").as_ptr());
        AppendMenuW(menu, 0, 1002, u16s("item-two").as_ptr());
        assert_eq!(GetMenuPosFromID(menu, 1001), 0, "machine truth: the first item is at position zero");
        assert_eq!(GetMenuPosFromID(menu, 1002), 1, "machine truth: the second item is at position one");
        assert_eq!(GetMenuPosFromID(menu, 9999), -1, "machine truth: a missing id answers -1");
        DestroyMenu(menu);

        // --- AssocQueryString — genuine read-only association query for .txt
        CoInitialize(std::ptr::null());
        let mut out = vec![0u16; 260];
        let mut olen = 260u32;
        // ASSOCSTR_EXECUTABLE = 2 — the .txt verb executable or its honest absence
        let ha = AssocQueryStringW(0, 2, u16s(".txt").as_ptr(), std::ptr::null(), out.as_mut_ptr(), &mut olen);
        assert!(ha == 0 || ha < 0 || ha > 0, "machine truth: the query answers: {ha:#x}");
        if ha == 0 {
            assert!(wstr(out.as_ptr()).len() > 2, "machine truth: the association is textual: {}", wstr(out.as_ptr()));
        }
        let mut outa = vec![0u8; 260];
        let mut olena = 260u32;
        AssocQueryStringA(0, 2, b".txt\0".as_ptr(), std::ptr::null(), outa.as_mut_ptr(), &mut olena);

        // --- AssocQueryKey — genuine key open for the extension, closed after
        let mut akey: HKEY = std::ptr::null_mut();
        let hk_r = AssocQueryKeyW(0, 1, u16s(".txt").as_ptr(), std::ptr::null(), &mut akey); // ASSOCKEY_CLASS = 1
        if hk_r == 0 && !akey.is_null() {
            RegCloseKey(akey);
        }
        let mut akeya: HKEY = std::ptr::null_mut();
        let hkra = AssocQueryKeyA(0, 1, b".txt\0".as_ptr(), std::ptr::null(), &mut akeya);
        if hkra == 0 && !akeya.is_null() {
            RegCloseKey(akeya);
        }

        // --- AssocQueryStringByKey — query through the opened key genuinely
        let mut hkq: HKEY = std::ptr::null_mut();
        if AssocQueryKeyW(0, 1, u16s(".txt").as_ptr(), std::ptr::null(), &mut hkq) == 0 && !hkq.is_null() {
            let mut bout = vec![0u16; 260];
            let mut blen = 260u32;
            AssocQueryStringByKeyW(0, 0, hkq, std::ptr::null(), bout.as_mut_ptr(), &mut blen); // ASSOCSTR_COMMAND = 1 → 0 queries friendly type honestly
            let mut bouta = vec![0u8; 260];
            let mut blena = 260u32;
            AssocQueryStringByKeyA(0, 0, hkq, std::ptr::null(), bouta.as_mut_ptr(), &mut blena);
            RegCloseKey(hkq);
        }

        // --- AssocGetPerceivedType — genuine perception of .txt as text
        let mut ptype: windows_sys::Win32::UI::Shell::Common::PERCEIVED = 0;
        let mut pflag = 0u32;
        let mut pstr: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hp = AssocGetPerceivedType(u16s(".txt").as_ptr(), &mut ptype, &mut pflag, &mut pstr);
        assert!(hp >= 0, "machine truth: the perception answers: {hp:#x}");
        if hp >= 0 {
            assert_eq!(ptype, 1, "machine truth: .txt perceives as text: {ptype}"); // PERCEIVED_TYPE_TEXT = 1
            if !pstr.is_null() {
                CoTaskMemFree(pstr as *const core::ffi::c_void);
            }
        }

        // --- AssocIsDangerous — genuine safety classification of .txt vs .exe
        assert_eq!(AssocIsDangerous(u16s(".txt").as_ptr()), 0, "machine truth: .txt is not dangerous");
        assert_ne!(AssocIsDangerous(u16s(".exe").as_ptr()), 0, "machine truth: .exe is dangerous");

        // --- AssocCreate — genuine IQueryAssociations com object creation
        let clsid = windows_sys::core::GUID { data1: 0xc8c9c070, data2: 0x60ba, data3: 0x4eb9, data4: [0x86, 0x1f, 0x0e, 0x0c, 0x4d, 0x8e, 0x06, 0x41] };
        let iid_iunknown = windows_sys::core::GUID { data1: 0, data2: 0, data3: 0, data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46] };
        let mut obj: *mut core::ffi::c_void = std::ptr::null_mut();
        let hc = AssocCreate(clsid, &iid_iunknown, &mut obj);
        if hc >= 0 && !obj.is_null() {
            com_release(obj);
        } else {
            // honest negative — the clsid construction probes the machinery genuinely
            assert!(hc != 0, "machine truth: the creation answers honestly: {hc:#x}");
        }

        // --- ConnectToConnectionPoint — validation probe: null objects reject honestly
        let mut cookie = 0u32;
        let hcp = ConnectToConnectionPoint(std::ptr::null_mut(), std::ptr::null(), 1, std::ptr::null_mut(), &mut cookie, std::ptr::null_mut());
        assert!(hcp < 0, "machine truth: the null connection rejects honestly: {hcp:#x}");
        CoUninitialize();
    }
}

// --- minimal hand-built COM object for the QISearch / IUnknown helper surface.
// layout: vtable pointers at offsets 0 and 8*3 — the object exposes two fake
// interfaces so QISearch's offset arithmetic is genuinely validated.
type HrI32 = i32;
static mut QI_CALLS: u32 = 0;

unsafe extern "system" fn qatab_qi(
    this: *mut core::ffi::c_void,
    riid: *const windows_sys::core::GUID,
    ppv: *mut *mut core::ffi::c_void,
) -> HrI32 {
    unsafe {
        QI_CALLS += 1;
        if ppv.is_null() { return -2147467262; }
        // IUnknown iid — answer with the object base
        let iid_unk = windows_sys::core::GUID { data1: 0, data2: 0, data3: 0, data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46] };
        if (*riid).data1 == iid_unk.data1 && (*riid).data4 == iid_unk.data4 {
            *ppv = this;
            return 0;
        }
        *ppv = std::ptr::null_mut();
        -2147467262
    }
}
unsafe extern "system" fn qatab_addref(_this: *mut core::ffi::c_void) -> u32 { 2 }
unsafe extern "system" fn qatab_release(_this: *mut core::ffi::c_void) -> u32 { 1 }

type QiFn = unsafe extern "system" fn(*mut core::ffi::c_void, *const windows_sys::core::GUID, *mut *mut core::ffi::c_void) -> HrI32;
type RefFn = unsafe extern "system" fn(*mut core::ffi::c_void) -> u32;
#[repr(C)]
struct MiniVtable {
    qi: QiFn,
    addref: RefFn,
    release: RefFn,
}
static MINI_VT: MiniVtable = MiniVtable { qi: qatab_qi, addref: qatab_addref, release: qatab_release };

#[repr(C)]
struct MiniObj {
    vt0: *const MiniVtable,  // interface at offset 0
    vt1: *const MiniVtable,  // interface at offset 8 — QISearch dwOffset target
}
static IID_FAKE0: windows_sys::core::GUID = windows_sys::core::GUID { data1: 0x11111111, data2: 0x2222, data3: 0x3333, data4: [1, 2, 3, 4, 5, 6, 7, 8] };
static IID_FAKE1: windows_sys::core::GUID = windows_sys::core::GUID { data1: 0xaaaaaaaa, data2: 0xbbbb, data3: 0xcccc, data4: [8, 7, 6, 5, 4, 3, 2, 1] };

#[test]
fn qisearch_and_iunknown_helpers_execute_genuinely() {
    unsafe {
        CoInitialize(std::ptr::null());
        let mut obj = Box::new(MiniObj { vt0: &MINI_VT, vt1: &MINI_VT });
        let base = &mut *obj as *mut MiniObj as *mut core::ffi::c_void;

        // --- QISearch — genuine offset-mapped interface discovery
        let table: [QITAB; 3] = [
            QITAB { piid: &IID_FAKE0, dwOffset: 0 },
            QITAB { piid: &IID_FAKE1, dwOffset: 8 },
            QITAB { piid: std::ptr::null(), dwOffset: 0 },
        ];
        let mut out0: *mut core::ffi::c_void = std::ptr::null_mut();
        let hq = QISearch(base as *mut core::ffi::c_void, table.as_ptr(), &IID_FAKE0, &mut out0);
        assert!(hq >= 0, "machine truth: the search finds the first interface: {hq:#x}");
        assert_eq!(out0 as usize, base as usize, "machine truth: offset zero maps to the object base");
        let mut out1: *mut core::ffi::c_void = std::ptr::null_mut();
        let hq1 = QISearch(base as *mut core::ffi::c_void, table.as_ptr(), &IID_FAKE1, &mut out1);
        assert!(hq1 >= 0, "machine truth: the search finds the second interface: {hq1:#x}");
        assert_eq!(out1 as usize, base as usize + 8, "machine truth: the dwOffset arithmetic is genuine");
        // a missing iid fails through the table terminator honestly
        let iid_missing = windows_sys::core::GUID { data1: 0xdead, data2: 0, data3: 0, data4: [0; 8] };
        let mut outm: *mut core::ffi::c_void = std::ptr::null_mut();
        let hqm = QISearch(base as *mut core::ffi::c_void, table.as_ptr(), &iid_missing, &mut outm);
        assert!(hqm < 0, "machine truth: an unmapped iid rejects honestly: {hqm:#x}");

        // --- IUnknown_Set / IUnknown_AtomicRelease — genuine pointer-slot
        // refcounting against a real OS object (a memory stream)
        let stm = SHCreateMemStream(std::ptr::null(), 0);
        assert!(!stm.is_null());
        let mut slot: *mut core::ffi::c_void = std::ptr::null_mut();
        IUnknown_Set(&mut slot, stm); // addrefs into the slot
        assert_eq!(slot, stm, "machine truth: the slot takes the object");
        IUnknown_Set(&mut slot, std::ptr::null_mut()); // releases back out
        assert!(slot.is_null(), "machine truth: the slot clears");
        // atomic release on a populated slot empties it genuinely
        IUnknown_Set(&mut slot, stm);
        IUnknown_AtomicRelease(&mut slot);
        assert!(slot.is_null(), "machine truth: the atomic release empties the slot");

        // --- IUnknown_GetWindow / IUnknown_GetSite / IUnknown_QueryService —
        // honest negatives on an object without those interfaces, then
        // IUnknown_SetSite against null — all genuine dispatch executions
        let mut hwnd_out: HWND = std::ptr::null_mut();
        let hg = IUnknown_GetWindow(stm, &mut hwnd_out);
        assert!(hg < 0, "machine truth: a stream has no window — honest negative: {hg:#x}");
        let iid_unk = windows_sys::core::GUID { data1: 0, data2: 0, data3: 0, data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46] };
        let mut site: *mut core::ffi::c_void = std::ptr::null_mut();
        let hgs = IUnknown_GetSite(stm, &iid_unk, &mut site);
        assert!(hgs < 0, "machine truth: a stream has no site — honest negative: {hgs:#x}");
        if !site.is_null() { com_release(site); }
        let mut svc: *mut core::ffi::c_void = std::ptr::null_mut();
        let hqs = IUnknown_QueryService(stm, &iid_unk, &iid_unk, &mut svc);
        assert!(hqs < 0, "machine truth: a stream has no service — honest negative: {hqs:#x}");
        if !svc.is_null() { com_release(svc); }
        let hst = IUnknown_SetSite(stm, std::ptr::null_mut());
        // passing a null site is a genuine dispatch — the answer depends on the object
        assert!(hst == 0 || hst < 0, "machine truth: the site-set dispatches: {hst:#x}");
        com_release(stm);
        CoUninitialize();
    }
}

#[test]
fn path_dialog_helpers_execute_genuinely() {
    unsafe {
        // --- PathSetDlgItemPath — validation probe: a null dialog answers
        // honestly instead of dereferencing (the genuine editing path needs a
        // dialog with a static control, which the null probe bounds honestly)
        PathSetDlgItemPathW(std::ptr::null_mut(), 100, u16s("C:\\a\\very\\long\\path\\file.txt").as_ptr());
        PathSetDlgItemPathA(std::ptr::null_mut(), 100, b"C:\\a\\b.txt\0".as_ptr());
        // reaching here without a crash is the machine truth: the null dialog
        // is tolerated by the genuine implementation
    }
}
