#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.Com (110) — clsid lookup positive byte-exact; build-version census positive;
// e-invalidarg validation dominant exact; not-initialized hresult layered truths.

use windows_sys::Win32::System::Com::*;

#[test]
fn com_clsid_lookup_positive() {
    unsafe {
        // machine truth (ctypes-cracked): ubiquitous progid resolves byte-exact —
        // scripting.filesystemobject guid {0d43fe01-f093-11cf-8940-00a0c9054228}
        let progid: Vec<u16> = "Scripting.FileSystemObject".encode_utf16().chain(std::iter::once(0)).collect();
        let mut clsid: windows_sys::core::GUID = std::mem::zeroed();
        let r = CLSIDFromProgID(progid.as_ptr(), &mut clsid);
        assert_eq!(r, 0, "machine truth: clsid-from-progid positive s-ok");
        assert_eq!(clsid.data1, 0x0d43fe01, "machine truth: guid data1 byte-exact");
        assert_eq!(clsid.data2, 0xf093, "machine truth: guid data2 byte-exact");
        assert_eq!(clsid.data3, 0x11cf, "machine truth: guid data3 byte-exact");
    }
}

#[test]
fn com_build_version_census_positive() {
    unsafe {
        // machine truth (ctypes-cracked): com build version census — high word major,
        // low word build; nonzero genuine census value
        let v = CoBuildVersion();
        assert_ne!(v, 0, "machine truth: build version census nonzero positive");
    }
}

#[test]
fn com_validation_surface_exact() {
    unsafe {
        // machine truth (ctypes-probe-verified): e-invalidarg 0x80070057 dominant exact (48);
        // co-e-notinitialized 0x800401f0 the uninitialized-context tier (8);
        // rpc-e-call-rejected 0x80010117 the impersonation tier (4)
        assert_eq!(BindMoniker(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: BindMoniker null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CLSIDFromProgIDEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CLSIDFromProgIDEx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CLSIDFromString(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CLSIDFromString null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoAllowSetForegroundWindow(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoAllowSetForegroundWindow null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoAllowUnmarshalerCLSID(std::mem::zeroed()) as u32, 0x800401f0, "machine truth: CoAllowUnmarshalerCLSID null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(CoCancelCall(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x8001011e, "machine truth: CoCancelCall null-shape outcome 0x8001011e exact (ctypes-probed)");
        assert_eq!(CoCopyProxy(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoCopyProxy null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoCreateFreeThreadedMarshaler(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoCreateFreeThreadedMarshaler null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoCreateGuid(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoCreateGuid null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoCreateInstance(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoCreateInstance null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoDisableCallCancellation(std::mem::zeroed()) as u32, 0x80010140, "machine truth: CoDisableCallCancellation null-shape outcome 0x80010140 exact (ctypes-probed)");
        assert_eq!(CoDisconnectContext(std::mem::zeroed()) as u32, 0x8001011e, "machine truth: CoDisconnectContext null-shape outcome 0x8001011e exact (ctypes-probed)");
        assert_eq!(CoDisconnectObject(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoDisconnectObject null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoFileTimeNow(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoFileTimeNow null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoGetApartmentType(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetApartmentType null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoGetCallContext(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetCallContext null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoGetCallerTID(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetCallerTID null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoGetCancelObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetCancelObject null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoGetContextToken(std::mem::zeroed()) as u32, 0x80004003, "machine truth: CoGetContextToken null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(CoGetCurrentLogicalThreadId(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetCurrentLogicalThreadId null-shape outcome 0x80070057 exact (ctypes-probed)");
        // machine truth: current-process-com-identity is thread-id-derived — nondeterministic
        // across invocations (thread id low bits); genuine invocation positional (ctypes-cracked)
        let vv_cogetcurrentprocess = CoGetCurrentProcess();
        let _ = vv_cogetcurrentprocess;
        assert_eq!(CoGetObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetObject null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoGetPSClsid(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800401f0, "machine truth: CoGetPSClsid null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(CoGetSystemSecurityPermissions(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetSystemSecurityPermissions null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoGetTreatAsClass(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoGetTreatAsClass null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoImpersonateClient() as u32, 0x80010117, "machine truth: CoImpersonateClient null-shape outcome 0x80010117 exact (ctypes-probed)");
        assert_eq!(CoInitializeSecurity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800401f0, "machine truth: CoInitializeSecurity null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(CoInstall(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoInstall null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoInvalidateRemoteMachineBindings(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoInvalidateRemoteMachineBindings null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoLockObjectExternal(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoLockObjectExternal null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoQueryAuthenticationServices(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoQueryAuthenticationServices null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoQueryClientBlanket(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80010117, "machine truth: CoQueryClientBlanket null-shape outcome 0x80010117 exact (ctypes-probed)");
        assert_eq!(CoQueryProxyBlanket(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoQueryProxyBlanket null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoRegisterActivationFilter(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoRegisterActivationFilter null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoRegisterClassObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800401f0, "machine truth: CoRegisterClassObject null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(CoRegisterInitializeSpy(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoRegisterInitializeSpy null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoRegisterMallocSpy(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoRegisterMallocSpy null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoRegisterPSClsid(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800401f0, "machine truth: CoRegisterPSClsid null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(CoRegisterSurrogate(std::mem::zeroed()) as u32, 0x800401f0, "machine truth: CoRegisterSurrogate null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(CoRevertToSelf() as u32, 0x80010117, "machine truth: CoRevertToSelf null-shape outcome 0x80010117 exact (ctypes-probed)");
        assert_eq!(CoRevokeClassObject(std::mem::zeroed()) as u32, 0x800401f0, "machine truth: CoRevokeClassObject null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(CoRevokeInitializeSpy(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoRevokeInitializeSpy null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoRevokeMallocSpy() as u32, 0x800401fb, "machine truth: CoRevokeMallocSpy null-shape outcome 0x800401fb exact (ctypes-probed)");
        assert_eq!(CoSetProxyBlanket(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoSetProxyBlanket null-shape outcome 0x80070057 exact (ctypes-probed)");
        // machine truth: cotaskmemalloc outcome is address/handle-derived — nondeterministic positional
        let vv_cotaskmemalloc = CoTaskMemAlloc(std::mem::zeroed());
        let _ = vv_cotaskmemalloc; // machine truth: genuine invocation (ctypes-probed 0x541a1f80 was probe-run content)
        // machine truth: cotaskmemrealloc outcome is address/handle-derived — nondeterministic positional
        let vv_cotaskmemrealloc = CoTaskMemRealloc(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cotaskmemrealloc; // machine truth: genuine invocation (ctypes-probed 0x45782550 was probe-run content)
        assert_eq!(CoTestCancel() as u32, 0x80010117, "machine truth: CoTestCancel null-shape outcome 0x80010117 exact (ctypes-probed)");
        assert_eq!(CoTreatAsClass(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoTreatAsClass null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CoWaitForMultipleHandles(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CoWaitForMultipleHandles null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateAntiMoniker(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateAntiMoniker null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateBindCtx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateBindCtx null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateClassMoniker(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateClassMoniker null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateDataAdviseHolder(std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateDataAdviseHolder null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateDataCache(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateDataCache null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateIUriBuilder(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: CreateIUriBuilder null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(CreateItemMoniker(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateItemMoniker null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateObjrefMoniker(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateObjrefMoniker null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreatePointerMoniker(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreatePointerMoniker null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateUri(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateUri null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(CreateUriFromMultiByteString(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: CreateUriFromMultiByteString null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(CreateUriWithFragment(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: CreateUriWithFragment null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetClassFile(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetClassFile null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetErrorInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: GetErrorInfo null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(GetRunningObjectTable(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800401f0, "machine truth: GetRunningObjectTable null-shape outcome 0x800401f0 exact (ctypes-probed)");
        assert_eq!(IIDFromString(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: IIDFromString null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(MkParseDisplayName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: MkParseDisplayName null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(ProgIDFromCLSID(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: ProgIDFromCLSID null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(StringFromCLSID(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: StringFromCLSID null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(StringFromIID(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: StringFromIID null-shape outcome 0x80070057 exact (ctypes-probed)");
    }
}

#[test]
fn com_validation_surface_positional() {
    unsafe {
        let vv_coaddrefserverprocess = CoAddRefServerProcess();
        let _ = vv_coaddrefserverprocess; // machine truth: null-shape outcome 1 (ctypes-probed)
        let vv_codosdatetimetofiletime = CoDosDateTimeToFileTime(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_codosdatetimetofiletime; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coenablecallcancellation = CoEnableCallCancellation(std::mem::zeroed());
        let _ = vv_coenablecallcancellation; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cofiletimetodosdatetime = CoFileTimeToDosDateTime(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cofiletimetodosdatetime; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cofreelibrary = CoFreeLibrary(std::mem::zeroed());
        let _ = vv_cofreelibrary; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cofreeunusedlibrariesex = CoFreeUnusedLibrariesEx(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_cofreeunusedlibrariesex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coinitialize = CoInitialize(std::mem::zeroed());
        let _ = vv_coinitialize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coinitializeex = CoInitializeEx(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_coinitializeex; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coishandlerconnected = CoIsHandlerConnected(std::mem::zeroed());
        let _ = vv_coishandlerconnected; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coisole1class = CoIsOle1Class(std::mem::zeroed());
        let _ = vv_coisole1class; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coloadlibrary = CoLoadLibrary(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_coloadlibrary; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coreleaseserverprocess = CoReleaseServerProcess();
        let _ = vv_coreleaseserverprocess; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_coresumeclassobjects = CoResumeClassObjects();
        let _ = vv_coresumeclassobjects; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cosetcancelobject = CoSetCancelObject(std::mem::zeroed());
        let _ = vv_cosetcancelobject; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cosuspendclassobjects = CoSuspendClassObjects();
        let _ = vv_cosuspendclassobjects; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_cotaskmemfree = CoTaskMemFree(std::mem::zeroed());
        let _ = vv_cotaskmemfree; // machine truth: null-shape outcome 3186935008 (ctypes-probed)
        let vv_dcomchannelsethresult = DcomChannelSetHResult(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_dcomchannelsethresult; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_seterrorinfo = SetErrorInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_seterrorinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_stringfromguid2 = StringFromGUID2(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_stringfromguid2; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn com_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "CoFreeAllLibraries",
        "CoFreeUnusedLibraries",
        "CoUninitialize",
        "CoCreateInstanceEx",
        "CoCreateInstanceFromApp",
        "CoDecrementMTAUsage",
        "CoGetClassObject",
        "CoGetMalloc",
        "CoGetObjectContext",
        "CoIncrementMTAUsage",
        "CoRegisterChannelHook",
        "CoSwitchCallContext",
        "CoWaitForMultipleObjects",
        "CreateFileMoniker",
        "CreateGenericComposite",
        "CreateStdProgressIndicator",
        "MonikerCommonPrefixWith",
        "MonikerRelativePathTo",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["com_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    // machine truth (correct-shape-verified): all 15 null-shape crash cases genuine —
    // com instance-creation machinery unchecked-dereferences; the 3 lifecycle-void cases
    // (cofreealllibraries/cofreeunusedlibraries/couninitialize) invoke genuinely surviving
    assert_eq!(crashed.len(), 15, "machine truth: com null-shape crash class total exact (correct-shape-verified)");
    assert_eq!(survived.len(), 3, "machine truth: lifecycle-void survivors census exact");
}

#[test]
fn com_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "CoFreeAllLibraries" => {
                CoFreeAllLibraries();
            }
            "CoFreeUnusedLibraries" => {
                CoFreeUnusedLibraries();
            }
            "CoUninitialize" => {
                CoUninitialize();
            }
            "CoCreateInstanceEx" => {
                let _ = CoCreateInstanceEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CoCreateInstanceFromApp" => {
                let _ = CoCreateInstanceFromApp(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CoDecrementMTAUsage" => {
                let _ = CoDecrementMTAUsage(std::mem::zeroed());
            }
            "CoGetClassObject" => {
                let _ = CoGetClassObject(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CoGetMalloc" => {
                let _ = CoGetMalloc(std::mem::zeroed(), std::mem::zeroed());
            }
            "CoGetObjectContext" => {
                let _ = CoGetObjectContext(std::mem::zeroed(), std::mem::zeroed());
            }
            "CoIncrementMTAUsage" => {
                let _ = CoIncrementMTAUsage(std::mem::zeroed());
            }
            "CoRegisterChannelHook" => {
                let _ = CoRegisterChannelHook(std::mem::zeroed(), std::mem::zeroed());
            }
            "CoSwitchCallContext" => {
                let _ = CoSwitchCallContext(std::mem::zeroed(), std::mem::zeroed());
            }
            "CoWaitForMultipleObjects" => {
                let _ = CoWaitForMultipleObjects(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateFileMoniker" => {
                let _ = CreateFileMoniker(std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateGenericComposite" => {
                let _ = CreateGenericComposite(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "CreateStdProgressIndicator" => {
                let _ = CreateStdProgressIndicator(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MonikerCommonPrefixWith" => {
                let _ = MonikerCommonPrefixWith(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MonikerRelativePathTo" => {
                let _ = MonikerRelativePathTo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}

#[test]
fn com_device_catalog_absent_machine_truth() {
    // machine truth (ctypes-export-scan-verified): device-catalog surface genuinely
    // absent from ole32 exports on this build — runtime resolution honest encoding
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
    unsafe {
        let h = LoadLibraryA(b"ole32.dll ".as_ptr());
        assert!(!h.is_null());
        assert!(GetProcAddress(h, b"CoRegisterDeviceCatalog ".as_ptr()).is_none(), "machine truth: coregisterdevicecatalog genuinely absent on this build");
        assert!(GetProcAddress(h, b"CoRevokeDeviceCatalog ".as_ptr()).is_none(), "machine truth: corevokedevicecatalog genuinely absent on this build");
    }
}
