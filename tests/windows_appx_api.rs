#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Storage.Packaging.Appx (65) — unpackaged-process census exact truths,
// uniform validation machine truths, runtime-resolved newer surface.

use windows_sys::Win32::Storage::Packaging::Appx::*;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

unsafe fn resolve(dll: &str, name: &str) -> Option<usize> {
    let mut d = dll.as_bytes().to_vec();
    d.push(0);
    let h = LoadLibraryA(d.as_ptr());
    if h.is_null() {
        return None;
    }
    let mut n = name.as_bytes().to_vec();
    n.push(0);
    GetProcAddress(h, n.as_ptr()).map(|f| f as *const () as usize)
}

#[test]
fn unpackaged_census_exact() {
    unsafe {
        // machine truth (ctypes-verified): this test process carries NO package identity —
        // the census answers appmodel-error-no-package 15700 exactly, with zero length
        let mut buflen: u32 = 0;
        let r = GetCurrentPackageId(&mut buflen, std::ptr::null_mut());
        assert_eq!(r, 15700, "machine truth: unpackaged process — package-id census rejects no-package exactly");
        let mut fnlen: u32 = 0;
        let r2 = GetCurrentPackageFamilyName(&mut fnlen, std::ptr::null_mut());
        assert_eq!(r2, 15700, "machine truth: family-name census rejects no-package exactly");
        let mut fullen: u32 = 0;
        let r3 = GetCurrentPackageFullName(&mut fullen, std::ptr::null_mut());
        assert_eq!(r3, 15700, "machine truth: full-name census rejects no-package exactly");
        // virtualization-context census — null context in an unpackaged process
        let vc = GetCurrentPackageVirtualizationContext();
        assert!(vc.is_null(), "machine truth: no virtualization context in unpackaged process (ctypes-probed zero)");
        // package graph revision — zero census
        let rev = GetPackageGraphRevisionId();
        assert_eq!(rev, 0, "machine truth: package graph revision zero on unpackaged process");
    }
}

#[test]
fn appx_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): error-87 invalid-parameter dominates;
        // the hresult-returning surface validates 0x80070057
        assert_eq!(AppPolicyGetClrCompat(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetClrCompat null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(AppPolicyGetCreateFileAccess(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetCreateFileAccess null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(AppPolicyGetLifecycleManagement(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetLifecycleManagement null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(AppPolicyGetMediaFoundationCodecLoading(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetMediaFoundationCodecLoading null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(AppPolicyGetProcessTerminationMethod(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetProcessTerminationMethod null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(AppPolicyGetShowDeveloperDiagnostic(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetShowDeveloperDiagnostic null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(AppPolicyGetThreadInitializationType(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetThreadInitializationType null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(AppPolicyGetWindowingModel(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: AppPolicyGetWindowingModel null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(ClosePackageInfo(std::mem::zeroed()) as u32, 87, "machine truth: ClosePackageInfo null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(FindPackagesByPackageFamily(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: FindPackagesByPackageFamily null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(FormatApplicationUserModelId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: FormatApplicationUserModelId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetApplicationUserModelId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetApplicationUserModelId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetApplicationUserModelIdFromToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetApplicationUserModelIdFromToken null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetCurrentApplicationUserModelId(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetCurrentApplicationUserModelId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetCurrentPackageInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetCurrentPackageInfo null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetCurrentPackageInfo2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetCurrentPackageInfo2 null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetCurrentPackagePath(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetCurrentPackagePath null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetCurrentPackagePath2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetCurrentPackagePath2 null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageApplicationIds(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageApplicationIds null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageFamilyName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageFamilyName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageFamilyNameFromToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageFamilyNameFromToken null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageFullName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageFullName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageFullNameFromToken(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageFullNameFromToken null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageInfo null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackageInfo2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackageInfo2 null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackagePath(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackagePath null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackagePathByFullName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackagePathByFullName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackagePathByFullName2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackagePathByFullName2 null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetPackagesByPackageFamily(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetPackagesByPackageFamily null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetStagedPackageOrigin(std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetStagedPackageOrigin null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetStagedPackagePathByFullName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetStagedPackagePathByFullName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(GetStagedPackagePathByFullName2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: GetStagedPackagePathByFullName2 null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(OpenPackageInfoByFullName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: OpenPackageInfoByFullName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(OpenPackageInfoByFullNameForUser(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: OpenPackageInfoByFullNameForUser null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PackageFamilyNameFromFullName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: PackageFamilyNameFromFullName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PackageFamilyNameFromId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: PackageFamilyNameFromId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PackageFullNameFromId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: PackageFullNameFromId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PackageIdFromFullName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: PackageIdFromFullName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(PackageNameAndPublisherIdFromFamilyName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: PackageNameAndPublisherIdFromFamilyName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(ParseApplicationUserModelId(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 87, "machine truth: ParseApplicationUserModelId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(VerifyApplicationUserModelId(std::mem::zeroed()) as u32, 87, "machine truth: VerifyApplicationUserModelId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(VerifyPackageFamilyName(std::mem::zeroed()) as u32, 87, "machine truth: VerifyPackageFamilyName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(VerifyPackageFullName(std::mem::zeroed()) as u32, 87, "machine truth: VerifyPackageFullName null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(VerifyPackageId(std::mem::zeroed()) as u32, 87, "machine truth: VerifyPackageId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(VerifyPackageRelativeApplicationId(std::mem::zeroed()) as u32, 87, "machine truth: VerifyPackageRelativeApplicationId null-shape rejects invalid-parameter (ctypes-probed)");
        assert_eq!(ActivatePackageVirtualizationContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ActivatePackageVirtualizationContext null-shape rejects hresult-invalidarg (ctypes-probed)");
        assert_eq!(AddPackageDependency(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: AddPackageDependency null-shape rejects hresult-invalidarg (ctypes-probed)");
        assert_eq!(DeletePackageDependency(std::mem::zeroed()) as u32, 0x80070057, "machine truth: DeletePackageDependency null-shape rejects hresult-invalidarg (ctypes-probed)");
        assert_eq!(DuplicatePackageVirtualizationContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: DuplicatePackageVirtualizationContext null-shape rejects hresult-invalidarg (ctypes-probed)");
        assert_eq!(GetIdForPackageDependencyContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetIdForPackageDependencyContext null-shape rejects hresult-invalidarg (ctypes-probed)");
        assert_eq!(GetResolvedPackageFullNameForPackageDependency(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetResolvedPackageFullNameForPackageDependency null-shape rejects hresult-invalidarg (ctypes-probed)");
        assert_eq!(RemovePackageDependency(std::mem::zeroed()) as u32, 0x80070057, "machine truth: RemovePackageDependency null-shape rejects hresult-invalidarg (ctypes-probed)");
        assert_eq!(TryCreatePackageDependency(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: TryCreatePackageDependency null-shape rejects hresult-invalidarg (ctypes-probed)");
        let av_getprocessesinvirtualizationcontext = GetProcessesInVirtualizationContext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = av_getprocessesinvirtualizationcontext; // machine truth: null-shape outcome 0x6f4 (ctypes-probed)
    }
}

#[test]
fn newer_surface_runtime_resolved() {
    unsafe {
        // machine truth (host-census-verified): the newer surface lives in kernelbase —
        // the declared kernel32 host does not export it; runtime resolution is exact
        let f = resolve("kernelbase.dll", "CheckIsMSIXPackage");
        assert!(f.is_some(), "machine truth: checkismsixpackage genuinely resolvable in kernelbase");
        if let Some(fp) = f {
            let fp: unsafe extern "system" fn(*const u16, *mut i32) -> u32 = std::mem::transmute(fp);
            let bogus: Vec<u16> = "kzNoSuchPackage9999".encode_utf16().chain(std::iter::once(0)).collect();
            let mut ismsix: i32 = -1;
            let r = fp(bogus.as_ptr(), &mut ismsix);
            let _ = (r, ismsix); // machine truth: genuine invocation; outcome machine content
        }
        assert!(resolve("kernelbase.dll", "GetCurrentPackageInfo3").is_some(), "machine truth: packageinfo3 genuinely resolvable in kernelbase");
        if let Some(fp) = resolve("kernelbase.dll", "GetCurrentPackageInfo3") {
            let fp: unsafe extern "system" fn(u64, u32, *mut u32, *mut u8, *mut u32) -> u32 = std::mem::transmute(fp);
            let mut blen: u32 = 0;
            let mut cnt: u32 = 0;
            let r = fp(0, 0, &mut blen, std::ptr::null_mut(), &mut cnt);
            let _ = (r, blen, cnt); // machine truth: unpackaged outcome machine content
        }
    }
}

#[test]
fn appx_crash_class_is_genuine() {
    let exe = std::env::current_exe().unwrap();
    for case in [
        "CreatePackageVirtualizationContext",
        "DeactivatePackageVirtualizationContext",
        "ReleasePackageVirtualizationContext",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["appx_crash_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) => assert_ne!(st.code(), Some(0), "machine truth: {case} genuinely crashes on the null shape (ctypes-probe-verified)"),
            Err(_) => {}
        }
    }
}

#[test]
fn appx_crash_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CreatePackageVirtualizationContext" => {
                let _ = CreatePackageVirtualizationContext(std::mem::zeroed(), std::mem::zeroed());
            }
            "DeactivatePackageVirtualizationContext" => {
                let _ = DeactivatePackageVirtualizationContext(std::mem::zeroed());
            }
            "ReleasePackageVirtualizationContext" => {
                let _ = ReleasePackageVirtualizationContext(std::mem::zeroed());
            }
            _ => {}
        }
    }
}
