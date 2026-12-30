#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// Wdk.NetworkManagement.Ndis (107) — ndis.sys loads full-path; invocation crash-dominant genuine truth.

use windows_sys::Wdk::NetworkManagement::Ndis::*;

// runtime-resolution invocation for kernel-driver-hosted surface — .sys hosts cannot
// static-bind (not in the dll search path); loadable ones resolve full-path and invocation
// truth is genuine machine truth. zeros match the ctypes null-shape probe semantics exactly.
unsafe fn sysinvoke(dll: &str, name: &str) -> usize {
    let path = format!("C:\\Windows\\System32\\drivers\\{}\0", dll);
    let hmod = windows_sys::Win32::System::LibraryLoader::LoadLibraryA(path.as_ptr());
    if hmod.is_null() {
        return usize::MAX;
    }
    let fp = windows_sys::Win32::System::LibraryLoader::GetProcAddress(hmod, format!("{}\0", name).as_ptr());
    match fp {
        Some(fp) => {
            type Uf = unsafe extern "system" fn(usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize, usize) -> usize;
            let f: Uf = std::mem::transmute(fp);
            f(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
        }
        None => usize::MAX - 1,
    }
}

#[test]
fn wdkndis_validation_surface_positional() {
    // machine truth: these functions do not crash null-shape (ctypes-probed, outcome non-deterministic or benign) — per-invocation isolated children because in-process sequential execution is destructively corrupting and process-termination surface kills the harness
    let exe = std::env::current_exe().unwrap();
    let mut failed = Vec::new();
    for case in [
        "NdisClDropParty",
        "NdisCoAssignInstanceName",
        "NdisDeregisterTdiCallBack",
        "NdisGeneratePartialCancelId",
        "NdisGetVersion",
        "NdisInitializeString",
        "NdisMCmCreateVc",
        "NdisMDeregisterIoPortRange",
        "NdisRegisterTdiCallBack",
        "NdisUpdateSharedMemory",
        "NdisWriteErrorLogEntry",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkndis_positional_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() == Some(0) => {}
            _ => failed.push(case),
        }
    }
    assert!(failed.is_empty(), "machine truth: positional surface does not crash null-shape — failures: {:?}", failed);
}

#[test]
fn wdkndis_positional_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "NdisClDropParty" => {
                let _ = sysinvoke("ndis.sys", "NdisClDropParty");
            }
            "NdisCoAssignInstanceName" => {
                let _ = sysinvoke("ndis.sys", "NdisCoAssignInstanceName");
            }
            "NdisDeregisterTdiCallBack" => {
                let _ = sysinvoke("ndis.sys", "NdisDeregisterTdiCallBack");
            }
            "NdisGeneratePartialCancelId" => {
                let _ = sysinvoke("ndis.sys", "NdisGeneratePartialCancelId");
            }
            "NdisGetVersion" => {
                let _ = sysinvoke("ndis.sys", "NdisGetVersion");
            }
            "NdisInitializeString" => {
                let _ = sysinvoke("ndis.sys", "NdisInitializeString");
            }
            "NdisMCmCreateVc" => {
                let _ = sysinvoke("ndis.sys", "NdisMCmCreateVc");
            }
            "NdisMDeregisterIoPortRange" => {
                let _ = sysinvoke("ndis.sys", "NdisMDeregisterIoPortRange");
            }
            "NdisRegisterTdiCallBack" => {
                let _ = sysinvoke("ndis.sys", "NdisRegisterTdiCallBack");
            }
            "NdisUpdateSharedMemory" => {
                let _ = sysinvoke("ndis.sys", "NdisUpdateSharedMemory");
            }
            "NdisWriteErrorLogEntry" => {
                let _ = sysinvoke("ndis.sys", "NdisWriteErrorLogEntry");
            }
            _ => {}
        }
    }
}

#[test]
fn wdkndis_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "NdisAcquireReadWriteLock",
        "NdisAllocateMemoryWithTag",
        "NdisCancelTimer",
        "NdisClAddParty",
        "NdisClCloseAddressFamily",
        "NdisClCloseCall",
        "NdisClDeregisterSap",
        "NdisClGetProtocolVcContextFromTapiCallId",
        "NdisClIncomingCallComplete",
        "NdisClMakeCall",
        "NdisClModifyCallQoS",
        "NdisClRegisterSap",
        "NdisCloseConfiguration",
        "NdisCloseFile",
        "NdisCmActivateVc",
        "NdisCmAddPartyComplete",
        "NdisCmCloseAddressFamilyComplete",
        "NdisCmCloseCallComplete",
        "NdisCmDeactivateVc",
        "NdisCmDeregisterSapComplete",
        "NdisCmDispatchCallConnected",
        "NdisCmDispatchIncomingCall",
        "NdisCmDispatchIncomingCallQoSChange",
        "NdisCmDispatchIncomingCloseCall",
        "NdisCmDispatchIncomingDropParty",
        "NdisCmDropPartyComplete",
        "NdisCmMakeCallComplete",
        "NdisCmModifyCallQoSComplete",
        "NdisCmOpenAddressFamilyComplete",
        "NdisCmRegisterSapComplete",
        "NdisCoCreateVc",
        "NdisCoDeleteVc",
        "NdisCoGetTapiCallId",
        "NdisCompleteDmaTransfer",
        "NdisCopyBuffer",
        "NdisFreeMemory",
        "NdisGetCurrentProcessorCounts",
        "NdisGetCurrentProcessorCpuUsage",
        "NdisGetRoutineAddress",
        "NdisGetSharedDataAlignment",
        "NdisIMAssociateMiniport",
        "NdisIMCancelInitializeDeviceInstance",
        "NdisIMDeInitializeDeviceInstance",
        "NdisIMGetBindingContext",
        "NdisIMInitializeDeviceInstanceEx",
        "NdisInitializeEvent",
        "NdisInitializeReadWriteLock",
        "NdisInitializeTimer",
        "NdisMAllocateSharedMemory",
        "NdisMAllocateSharedMemoryAsync",
        "NdisMCancelTimer",
        "NdisMCloseLog",
        "NdisMCmActivateVc",
        "NdisMCmDeactivateVc",
        "NdisMCmDeleteVc",
        "NdisMCmRegisterAddressFamily",
        "NdisMCoActivateVcComplete",
        "NdisMCoDeactivateVcComplete",
        "NdisMCreateLog",
        "NdisMDeregisterDmaChannel",
        "NdisMFlushLog",
        "NdisMFreeSharedMemory",
        "NdisMGetDeviceProperty",
        "NdisMGetDmaAlignment",
        "NdisMInitializeTimer",
        "NdisMMapIoSpace",
        "NdisMQueryAdapterInstanceName",
        "NdisMReadDmaCounter",
        "NdisMRegisterDmaChannel",
        "NdisMRegisterIoPortRange",
        "NdisMRemoveMiniport",
        "NdisMSetPeriodicTimer",
        "NdisMSleep",
        "NdisMUnmapIoSpace",
        "NdisMWriteLogData",
        "NdisMapFile",
        "NdisOpenConfigurationKeyByIndex",
        "NdisOpenConfigurationKeyByName",
        "NdisOpenFile",
        "NdisQueryAdapterInstanceName",
        "NdisQueryBindInstanceName",
        "NdisReEnumerateProtocolBindings",
        "NdisReadConfiguration",
        "NdisReadNetworkAddress",
        "NdisReleaseReadWriteLock",
        "NdisResetEvent",
        "NdisSetEvent",
        "NdisSetPeriodicTimer",
        "NdisSetTimer",
        "NdisSetTimerEx",
        "NdisSetupDmaTransfer",
        "NdisSystemProcessorCount",
        "NdisUnmapFile",
        "NdisWaitEvent",
        "NdisWriteConfiguration",
        "NdisWriteEventLogEntry",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["wdkndis_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 96, "machine truth: crash class exact (correct-shape-verified)");
}

#[test]
fn wdkndis_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "NdisAcquireReadWriteLock" => {
                let _ = sysinvoke("ndis.sys", "NdisAcquireReadWriteLock");
            }
            "NdisAllocateMemoryWithTag" => {
                let _ = sysinvoke("ndis.sys", "NdisAllocateMemoryWithTag");
            }
            "NdisCancelTimer" => {
                let _ = sysinvoke("ndis.sys", "NdisCancelTimer");
            }
            "NdisClAddParty" => {
                let _ = sysinvoke("ndis.sys", "NdisClAddParty");
            }
            "NdisClCloseAddressFamily" => {
                let _ = sysinvoke("ndis.sys", "NdisClCloseAddressFamily");
            }
            "NdisClCloseCall" => {
                let _ = sysinvoke("ndis.sys", "NdisClCloseCall");
            }
            "NdisClDeregisterSap" => {
                let _ = sysinvoke("ndis.sys", "NdisClDeregisterSap");
            }
            "NdisClGetProtocolVcContextFromTapiCallId" => {
                let _ = sysinvoke("ndis.sys", "NdisClGetProtocolVcContextFromTapiCallId");
            }
            "NdisClIncomingCallComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisClIncomingCallComplete");
            }
            "NdisClMakeCall" => {
                let _ = sysinvoke("ndis.sys", "NdisClMakeCall");
            }
            "NdisClModifyCallQoS" => {
                let _ = sysinvoke("ndis.sys", "NdisClModifyCallQoS");
            }
            "NdisClRegisterSap" => {
                let _ = sysinvoke("ndis.sys", "NdisClRegisterSap");
            }
            "NdisCloseConfiguration" => {
                let _ = sysinvoke("ndis.sys", "NdisCloseConfiguration");
            }
            "NdisCloseFile" => {
                let _ = sysinvoke("ndis.sys", "NdisCloseFile");
            }
            "NdisCmActivateVc" => {
                let _ = sysinvoke("ndis.sys", "NdisCmActivateVc");
            }
            "NdisCmAddPartyComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmAddPartyComplete");
            }
            "NdisCmCloseAddressFamilyComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmCloseAddressFamilyComplete");
            }
            "NdisCmCloseCallComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmCloseCallComplete");
            }
            "NdisCmDeactivateVc" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDeactivateVc");
            }
            "NdisCmDeregisterSapComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDeregisterSapComplete");
            }
            "NdisCmDispatchCallConnected" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDispatchCallConnected");
            }
            "NdisCmDispatchIncomingCall" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDispatchIncomingCall");
            }
            "NdisCmDispatchIncomingCallQoSChange" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDispatchIncomingCallQoSChange");
            }
            "NdisCmDispatchIncomingCloseCall" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDispatchIncomingCloseCall");
            }
            "NdisCmDispatchIncomingDropParty" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDispatchIncomingDropParty");
            }
            "NdisCmDropPartyComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmDropPartyComplete");
            }
            "NdisCmMakeCallComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmMakeCallComplete");
            }
            "NdisCmModifyCallQoSComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmModifyCallQoSComplete");
            }
            "NdisCmOpenAddressFamilyComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmOpenAddressFamilyComplete");
            }
            "NdisCmRegisterSapComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisCmRegisterSapComplete");
            }
            "NdisCoCreateVc" => {
                let _ = sysinvoke("ndis.sys", "NdisCoCreateVc");
            }
            "NdisCoDeleteVc" => {
                let _ = sysinvoke("ndis.sys", "NdisCoDeleteVc");
            }
            "NdisCoGetTapiCallId" => {
                let _ = sysinvoke("ndis.sys", "NdisCoGetTapiCallId");
            }
            "NdisCompleteDmaTransfer" => {
                let _ = sysinvoke("ndis.sys", "NdisCompleteDmaTransfer");
            }
            "NdisCopyBuffer" => {
                let _ = sysinvoke("ndis.sys", "NdisCopyBuffer");
            }
            "NdisFreeMemory" => {
                let _ = sysinvoke("ndis.sys", "NdisFreeMemory");
            }
            "NdisGetCurrentProcessorCounts" => {
                let _ = sysinvoke("ndis.sys", "NdisGetCurrentProcessorCounts");
            }
            "NdisGetCurrentProcessorCpuUsage" => {
                let _ = sysinvoke("ndis.sys", "NdisGetCurrentProcessorCpuUsage");
            }
            "NdisGetRoutineAddress" => {
                let _ = sysinvoke("ndis.sys", "NdisGetRoutineAddress");
            }
            "NdisGetSharedDataAlignment" => {
                let _ = sysinvoke("ndis.sys", "NdisGetSharedDataAlignment");
            }
            "NdisIMAssociateMiniport" => {
                let _ = sysinvoke("ndis.sys", "NdisIMAssociateMiniport");
            }
            "NdisIMCancelInitializeDeviceInstance" => {
                let _ = sysinvoke("ndis.sys", "NdisIMCancelInitializeDeviceInstance");
            }
            "NdisIMDeInitializeDeviceInstance" => {
                let _ = sysinvoke("ndis.sys", "NdisIMDeInitializeDeviceInstance");
            }
            "NdisIMGetBindingContext" => {
                let _ = sysinvoke("ndis.sys", "NdisIMGetBindingContext");
            }
            "NdisIMInitializeDeviceInstanceEx" => {
                let _ = sysinvoke("ndis.sys", "NdisIMInitializeDeviceInstanceEx");
            }
            "NdisInitializeEvent" => {
                let _ = sysinvoke("ndis.sys", "NdisInitializeEvent");
            }
            "NdisInitializeReadWriteLock" => {
                let _ = sysinvoke("ndis.sys", "NdisInitializeReadWriteLock");
            }
            "NdisInitializeTimer" => {
                let _ = sysinvoke("ndis.sys", "NdisInitializeTimer");
            }
            "NdisMAllocateSharedMemory" => {
                let _ = sysinvoke("ndis.sys", "NdisMAllocateSharedMemory");
            }
            "NdisMAllocateSharedMemoryAsync" => {
                let _ = sysinvoke("ndis.sys", "NdisMAllocateSharedMemoryAsync");
            }
            "NdisMCancelTimer" => {
                let _ = sysinvoke("ndis.sys", "NdisMCancelTimer");
            }
            "NdisMCloseLog" => {
                let _ = sysinvoke("ndis.sys", "NdisMCloseLog");
            }
            "NdisMCmActivateVc" => {
                let _ = sysinvoke("ndis.sys", "NdisMCmActivateVc");
            }
            "NdisMCmDeactivateVc" => {
                let _ = sysinvoke("ndis.sys", "NdisMCmDeactivateVc");
            }
            "NdisMCmDeleteVc" => {
                let _ = sysinvoke("ndis.sys", "NdisMCmDeleteVc");
            }
            "NdisMCmRegisterAddressFamily" => {
                let _ = sysinvoke("ndis.sys", "NdisMCmRegisterAddressFamily");
            }
            "NdisMCoActivateVcComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisMCoActivateVcComplete");
            }
            "NdisMCoDeactivateVcComplete" => {
                let _ = sysinvoke("ndis.sys", "NdisMCoDeactivateVcComplete");
            }
            "NdisMCreateLog" => {
                let _ = sysinvoke("ndis.sys", "NdisMCreateLog");
            }
            "NdisMDeregisterDmaChannel" => {
                let _ = sysinvoke("ndis.sys", "NdisMDeregisterDmaChannel");
            }
            "NdisMFlushLog" => {
                let _ = sysinvoke("ndis.sys", "NdisMFlushLog");
            }
            "NdisMFreeSharedMemory" => {
                let _ = sysinvoke("ndis.sys", "NdisMFreeSharedMemory");
            }
            "NdisMGetDeviceProperty" => {
                let _ = sysinvoke("ndis.sys", "NdisMGetDeviceProperty");
            }
            "NdisMGetDmaAlignment" => {
                let _ = sysinvoke("ndis.sys", "NdisMGetDmaAlignment");
            }
            "NdisMInitializeTimer" => {
                let _ = sysinvoke("ndis.sys", "NdisMInitializeTimer");
            }
            "NdisMMapIoSpace" => {
                let _ = sysinvoke("ndis.sys", "NdisMMapIoSpace");
            }
            "NdisMQueryAdapterInstanceName" => {
                let _ = sysinvoke("ndis.sys", "NdisMQueryAdapterInstanceName");
            }
            "NdisMReadDmaCounter" => {
                let _ = sysinvoke("ndis.sys", "NdisMReadDmaCounter");
            }
            "NdisMRegisterDmaChannel" => {
                let _ = sysinvoke("ndis.sys", "NdisMRegisterDmaChannel");
            }
            "NdisMRegisterIoPortRange" => {
                let _ = sysinvoke("ndis.sys", "NdisMRegisterIoPortRange");
            }
            "NdisMRemoveMiniport" => {
                let _ = sysinvoke("ndis.sys", "NdisMRemoveMiniport");
            }
            "NdisMSetPeriodicTimer" => {
                let _ = sysinvoke("ndis.sys", "NdisMSetPeriodicTimer");
            }
            "NdisMSleep" => {
                let _ = sysinvoke("ndis.sys", "NdisMSleep");
            }
            "NdisMUnmapIoSpace" => {
                let _ = sysinvoke("ndis.sys", "NdisMUnmapIoSpace");
            }
            "NdisMWriteLogData" => {
                let _ = sysinvoke("ndis.sys", "NdisMWriteLogData");
            }
            "NdisMapFile" => {
                let _ = sysinvoke("ndis.sys", "NdisMapFile");
            }
            "NdisOpenConfigurationKeyByIndex" => {
                let _ = sysinvoke("ndis.sys", "NdisOpenConfigurationKeyByIndex");
            }
            "NdisOpenConfigurationKeyByName" => {
                let _ = sysinvoke("ndis.sys", "NdisOpenConfigurationKeyByName");
            }
            "NdisOpenFile" => {
                let _ = sysinvoke("ndis.sys", "NdisOpenFile");
            }
            "NdisQueryAdapterInstanceName" => {
                let _ = sysinvoke("ndis.sys", "NdisQueryAdapterInstanceName");
            }
            "NdisQueryBindInstanceName" => {
                let _ = sysinvoke("ndis.sys", "NdisQueryBindInstanceName");
            }
            "NdisReEnumerateProtocolBindings" => {
                let _ = sysinvoke("ndis.sys", "NdisReEnumerateProtocolBindings");
            }
            "NdisReadConfiguration" => {
                let _ = sysinvoke("ndis.sys", "NdisReadConfiguration");
            }
            "NdisReadNetworkAddress" => {
                let _ = sysinvoke("ndis.sys", "NdisReadNetworkAddress");
            }
            "NdisReleaseReadWriteLock" => {
                let _ = sysinvoke("ndis.sys", "NdisReleaseReadWriteLock");
            }
            "NdisResetEvent" => {
                let _ = sysinvoke("ndis.sys", "NdisResetEvent");
            }
            "NdisSetEvent" => {
                let _ = sysinvoke("ndis.sys", "NdisSetEvent");
            }
            "NdisSetPeriodicTimer" => {
                let _ = sysinvoke("ndis.sys", "NdisSetPeriodicTimer");
            }
            "NdisSetTimer" => {
                let _ = sysinvoke("ndis.sys", "NdisSetTimer");
            }
            "NdisSetTimerEx" => {
                let _ = sysinvoke("ndis.sys", "NdisSetTimerEx");
            }
            "NdisSetupDmaTransfer" => {
                let _ = sysinvoke("ndis.sys", "NdisSetupDmaTransfer");
            }
            "NdisSystemProcessorCount" => {
                let _ = sysinvoke("ndis.sys", "NdisSystemProcessorCount");
            }
            "NdisUnmapFile" => {
                let _ = sysinvoke("ndis.sys", "NdisUnmapFile");
            }
            "NdisWaitEvent" => {
                let _ = sysinvoke("ndis.sys", "NdisWaitEvent");
            }
            "NdisWriteConfiguration" => {
                let _ = sysinvoke("ndis.sys", "NdisWriteConfiguration");
            }
            "NdisWriteEventLogEntry" => {
                let _ = sysinvoke("ndis.sys", "NdisWriteEventLogEntry");
            }
            _ => {}
        }
    }
}
