#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// NetworkManagement.Rras (277) — invalid-argument 0x57 dominant 146; rras service-
// flavored validation exact tiers; crash class child-verified.

use windows_sys::Win32::NetworkManagement::Rras::*;

#[test]
fn rras_validation_surface_exact() {
    unsafe {
        assert_eq!(MgmAddGroupMembershipEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmAddGroupMembershipEntry null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmDeRegisterMProtocol(std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmDeRegisterMProtocol null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmDeleteGroupMembershipEntry(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmDeleteGroupMembershipEntry null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGetFirstMfe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGetFirstMfe null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGetFirstMfeStats(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGetFirstMfeStats null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGetMfe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGetMfe null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGetMfeStats(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGetMfeStats null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGetNextMfe(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGetNextMfe null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGetNextMfeStats(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGetNextMfeStats null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGetProtocolOnInterface(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGetProtocolOnInterface null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGroupEnumerationEnd(std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGroupEnumerationEnd null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGroupEnumerationGetNext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGroupEnumerationGetNext null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmGroupEnumerationStart(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmGroupEnumerationStart null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmRegisterMProtocol(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmRegisterMProtocol null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmReleaseInterfaceOwnership(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmReleaseInterfaceOwnership null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MgmTakeInterfaceOwnership(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x3eb, "machine truth: MgmTakeInterfaceOwnership null-shape outcome 0x3eb exact (ctypes-probed)");
        assert_eq!(MprAdminBufferFree(std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminBufferFree null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminConnectionClearStats(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminConnectionClearStats null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminConnectionEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminConnectionEnum null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminConnectionEnumEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminConnectionEnumEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminConnectionGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminConnectionGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminConnectionGetInfoEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminConnectionGetInfoEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminDeregisterConnectionNotification(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminDeregisterConnectionNotification null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminDeviceEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminDeviceEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminEstablishDomainRasServer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x54b, "machine truth: MprAdminEstablishDomainRasServer null-shape outcome 0x54b exact (ctypes-probed)");
        assert_eq!(MprAdminGetErrorString(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminGetErrorString null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminGetPDCServer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminGetPDCServer null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceConnect(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminInterfaceConnect null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceCreate null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceDelete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminInterfaceDelete null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceDeviceGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceDeviceGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceDeviceSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceDeviceSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceDisconnect(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminInterfaceDisconnect null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminInterfaceEnum null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceGetCredentials(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6ba, "machine truth: MprAdminInterfaceGetCredentials null-shape outcome 0x6ba exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceGetCredentialsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceGetCredentialsEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceGetCustomInfoEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: MprAdminInterfaceGetCustomInfoEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceGetHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceGetHandle null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceQueryUpdateResult(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceQueryUpdateResult null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceSetCredentials(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceSetCredentials null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceSetCredentialsEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceSetCredentialsEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceSetCustomInfoEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: MprAdminInterfaceSetCustomInfoEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceTransportAdd(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceTransportAdd null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceTransportGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceTransportGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceTransportRemove(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminInterfaceTransportRemove null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceTransportSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminInterfaceTransportSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceUpdatePhonebookInfo(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminInterfaceUpdatePhonebookInfo null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminInterfaceUpdateRoutes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminInterfaceUpdateRoutes null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminIsDomainRasServer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminIsDomainRasServer null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminIsServiceInitialized(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminIsServiceInitialized null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBBufferFree(std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBBufferFree null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBEntryCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBEntryCreate null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBEntryDelete(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBEntryDelete null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBEntryGet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBEntryGet null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBEntryGetFirst(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBEntryGetFirst null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBEntryGetNext(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBEntryGetNext null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBEntrySet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBEntrySet null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminMIBServerConnect(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminMIBServerConnect null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminPortClearStats(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminPortClearStats null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminPortDisconnect(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminPortDisconnect null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminPortEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminPortEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminPortGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminPortGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminPortReset(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminPortReset null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminRegisterConnectionNotification(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminRegisterConnectionNotification null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminSendUserMessage(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x32, "machine truth: MprAdminSendUserMessage null-shape outcome 0x32 exact (ctypes-probed)");
        assert_eq!(MprAdminServerConnect(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminServerConnect null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminServerGetCredentials(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminServerGetCredentials null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminServerGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminServerGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminServerGetInfoEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: MprAdminServerGetInfoEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(MprAdminServerSetCredentials(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminServerSetCredentials null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminServerSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x32, "machine truth: MprAdminServerSetInfo null-shape outcome 0x32 exact (ctypes-probed)");
        assert_eq!(MprAdminServerSetInfoEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: MprAdminServerSetInfoEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(MprAdminTransportCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminTransportCreate null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminTransportGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminTransportGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminTransportSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminTransportSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminUpdateConnection(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6a6, "machine truth: MprAdminUpdateConnection null-shape outcome 0x6a6 exact (ctypes-probed)");
        assert_eq!(MprAdminUserGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminUserGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprAdminUserSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprAdminUserSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigFilterGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigFilterGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigFilterSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigFilterSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigGetFriendlyName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigGetFriendlyName null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigGetGuidName(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigGetGuidName null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceCreate null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceDelete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceDelete null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceGetCustomInfoEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceGetCustomInfoEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceGetHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceGetHandle null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceSetCustomInfoEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceSetCustomInfoEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceTransportAdd(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceTransportAdd null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceTransportEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceTransportEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceTransportGetHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceTransportGetHandle null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceTransportGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceTransportGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceTransportRemove(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceTransportRemove null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigInterfaceTransportSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigInterfaceTransportSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigServerBackup(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigServerBackup null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigServerConnect(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigServerConnect null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigServerGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigServerGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigServerGetInfoEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigServerGetInfoEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigServerRefresh(std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigServerRefresh null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigServerRestore(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigServerRestore null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigServerSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x32, "machine truth: MprConfigServerSetInfo null-shape outcome 0x32 exact (ctypes-probed)");
        assert_eq!(MprConfigServerSetInfoEx(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigServerSetInfoEx null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigTransportCreate(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigTransportCreate null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigTransportDelete(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigTransportDelete null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigTransportEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigTransportEnum null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigTransportGetHandle(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigTransportGetHandle null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigTransportGetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigTransportGetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprConfigTransportSetInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprConfigTransportSetInfo null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoBlockAdd(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoBlockAdd null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoBlockFind(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoBlockFind null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoBlockRemove(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoBlockRemove null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoBlockSet(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoBlockSet null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoCreate(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoCreate null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoDelete(std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoDelete null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoDuplicate(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoDuplicate null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(MprInfoRemoveAll(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: MprInfoRemoveAll null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasClearConnectionStatistics(std::mem::zeroed()) as u32, 0x6, "machine truth: RasClearConnectionStatistics null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasClearLinkStatistics(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasClearLinkStatistics null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasConnectionNotificationA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasConnectionNotificationA null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasConnectionNotificationW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasConnectionNotificationW null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasCreatePhonebookEntryA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x78, "machine truth: RasCreatePhonebookEntryA null-shape outcome 0x78 exact (ctypes-probed)");
        assert_eq!(RasCreatePhonebookEntryW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x78, "machine truth: RasCreatePhonebookEntryW null-shape outcome 0x78 exact (ctypes-probed)");
        assert_eq!(RasDeleteEntryA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasDeleteEntryA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasDeleteEntryW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasDeleteEntryW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasDeleteSubEntryA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasDeleteSubEntryA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasDeleteSubEntryW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasDeleteSubEntryW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasDialA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasDialA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasDialW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasDialW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEditPhonebookEntryA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x78, "machine truth: RasEditPhonebookEntryA null-shape outcome 0x78 exact (ctypes-probed)");
        assert_eq!(RasEditPhonebookEntryW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x78, "machine truth: RasEditPhonebookEntryW null-shape outcome 0x78 exact (ctypes-probed)");
        assert_eq!(RasEnumAutodialAddressesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumAutodialAddressesA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEnumAutodialAddressesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumAutodialAddressesW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEnumConnectionsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumConnectionsA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEnumConnectionsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumConnectionsW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEnumDevicesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumDevicesA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEnumDevicesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumDevicesW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEnumEntriesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumEntriesA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasEnumEntriesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasEnumEntriesW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetAutodialAddressW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetAutodialAddressW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetAutodialEnableA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetAutodialEnableA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetAutodialEnableW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetAutodialEnableW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetAutodialParamA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetAutodialParamA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetAutodialParamW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetAutodialParamW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetConnectStatusA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasGetConnectStatusA null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasGetConnectStatusW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasGetConnectStatusW null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasGetConnectionStatistics(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetConnectionStatistics null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetCountryInfoA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetCountryInfoA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetCountryInfoW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetCountryInfoW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetCredentialsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetCredentialsA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetCredentialsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetCredentialsW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetCustomAuthDataA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetCustomAuthDataA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetCustomAuthDataW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetCustomAuthDataW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetEapUserDataA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetEapUserDataA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetEapUserDataW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetEapUserDataW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetEapUserIdentityA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x1e7, "machine truth: RasGetEapUserIdentityA null-shape outcome 0x1e7 exact (ctypes-probed)");
        assert_eq!(RasGetEapUserIdentityW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetEapUserIdentityW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetEntryDialParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetEntryDialParamsA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetEntryDialParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetEntryDialParamsW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetEntryPropertiesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetEntryPropertiesA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetEntryPropertiesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetEntryPropertiesW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetErrorStringA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetErrorStringA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetErrorStringW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetErrorStringW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetLinkStatistics(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetLinkStatistics null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetPCscf(std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetPCscf null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetProjectionInfoA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasGetProjectionInfoA null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasGetProjectionInfoEx(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasGetProjectionInfoEx null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasGetProjectionInfoW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasGetProjectionInfoW null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasGetSubEntryHandleA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetSubEntryHandleA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetSubEntryHandleW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetSubEntryHandleW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetSubEntryPropertiesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetSubEntryPropertiesA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasGetSubEntryPropertiesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasGetSubEntryPropertiesW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasHangUpA(std::mem::zeroed()) as u32, 0x6, "machine truth: RasHangUpA null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasHangUpW(std::mem::zeroed()) as u32, 0x6, "machine truth: RasHangUpW null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasInvokeEapUI(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x6, "machine truth: RasInvokeEapUI null-shape outcome 0x6 exact (ctypes-probed)");
        assert_eq!(RasRenameEntryA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasRenameEntryA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasRenameEntryW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasRenameEntryW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetAutodialAddressA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetAutodialAddressA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetAutodialAddressW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetAutodialAddressW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetAutodialParamA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetAutodialParamA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetAutodialParamW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetAutodialParamW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetCredentialsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetCredentialsA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetCredentialsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetCredentialsW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetCustomAuthDataA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetCustomAuthDataA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetCustomAuthDataW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetCustomAuthDataW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetEapUserDataA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetEapUserDataA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetEapUserDataW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetEapUserDataW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetEntryDialParamsA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetEntryDialParamsA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetEntryDialParamsW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetEntryDialParamsW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetEntryPropertiesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetEntryPropertiesA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetEntryPropertiesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetEntryPropertiesW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetSubEntryPropertiesA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetSubEntryPropertiesA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasSetSubEntryPropertiesW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasSetSubEntryPropertiesW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasUpdateConnection(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasUpdateConnection null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasValidateEntryNameA(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasValidateEntryNameA null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RasValidateEntryNameW(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RasValidateEntryNameW null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RtmConvertIpv6AddressAndLengthToNetAddress(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RtmConvertIpv6AddressAndLengthToNetAddress null-shape outcome 0x57 exact (ctypes-probed)");
        assert_eq!(RtmConvertNetAddressToIpv6AddressAndLength(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x57, "machine truth: RtmConvertNetAddressToIpv6AddressAndLength null-shape outcome 0x57 exact (ctypes-probed)");
    }
}

#[test]
fn rras_validation_surface_positional() {
    unsafe {
        let vv_mpradminisservicerunning = MprAdminIsServiceRunning(std::mem::zeroed());
        let _ = vv_mpradminisservicerunning; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_mpradminmibserverdisconnect = MprAdminMIBServerDisconnect(std::mem::zeroed());
        let _ = vv_mpradminmibserverdisconnect; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_mpradminserverdisconnect = MprAdminServerDisconnect(std::mem::zeroed());
        let _ = vv_mpradminserverdisconnect; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
        let vv_mprconfigbufferfree = MprConfigBufferFree(std::mem::zeroed());
        let _ = vv_mprconfigbufferfree; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_mprconfigserverdisconnect = MprConfigServerDisconnect(std::mem::zeroed());
        let _ = vv_mprconfigserverdisconnect; // machine truth: null-shape outcome 87 (ctypes-probed)
        let vv_mprinfoblockquerysize = MprInfoBlockQuerySize(std::mem::zeroed());
        let _ = vv_mprinfoblockquerysize; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_rasfreeeapuseridentitya = RasFreeEapUserIdentityA(std::mem::zeroed());
        let _ = vv_rasfreeeapuseridentitya; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_rasfreeeapuseridentityw = RasFreeEapUserIdentityW(std::mem::zeroed());
        let _ = vv_rasfreeeapuseridentityw; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_rassetautodialenablea = RasSetAutodialEnableA(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_rassetautodialenablea; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_rassetautodialenablew = RasSetAutodialEnableW(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_rassetautodialenablew; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_rtmreferencehandles = RtmReferenceHandles(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_rtmreferencehandles; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_rtmreleaseentities = RtmReleaseEntities(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_rtmreleaseentities; // machine truth: null-shape outcome 0 (ctypes-probed)
        let vv_rtmreleaseentityinfo = RtmReleaseEntityInfo(std::mem::zeroed(), std::mem::zeroed());
        let _ = vv_rtmreleaseentityinfo; // machine truth: null-shape outcome 0 (ctypes-probed)
    }
}

#[test]
fn rras_crash_candidates_verified() {
    let exe = std::env::current_exe().unwrap();
    let mut crashed = Vec::new();
    let mut survived = Vec::new();
    for case in [
        "MprAdminConnectionRemoveQuarantine",
        "MprConfigServerInstall",
        "RasDialDlgA",
        "RasDialDlgW",
        "RasEntryDlgA",
        "RasEntryDlgW",
        "RasGetAutodialAddressA",
        "RasPhonebookDlgA",
        "RasPhonebookDlgW",
        "RtmAddNextHop",
        "RtmAddRouteToDest",
        "RtmBlockMethods",
        "RtmCreateDestEnum",
        "RtmCreateNextHopEnum",
        "RtmCreateRouteEnum",
        "RtmCreateRouteList",
        "RtmCreateRouteListEnum",
        "RtmDeleteEnumHandle",
        "RtmDeleteNextHop",
        "RtmDeleteRouteList",
        "RtmDeleteRouteToDest",
        "RtmDeregisterEntity",
        "RtmDeregisterFromChangeNotification",
        "RtmFindNextHop",
        "RtmGetChangeStatus",
        "RtmGetChangedDests",
        "RtmGetDestInfo",
        "RtmGetEntityInfo",
        "RtmGetEntityMethods",
        "RtmGetEnumDests",
        "RtmGetEnumNextHops",
        "RtmGetEnumRoutes",
        "RtmGetExactMatchDestination",
        "RtmGetExactMatchRoute",
        "RtmGetLessSpecificDestination",
        "RtmGetListEnumRoutes",
        "RtmGetMostSpecificDestination",
        "RtmGetNextHopInfo",
        "RtmGetNextHopPointer",
        "RtmGetOpaqueInformationPointer",
        "RtmGetRegisteredEntities",
        "RtmGetRouteInfo",
        "RtmGetRoutePointer",
        "RtmHoldDestination",
        "RtmIgnoreChangedDests",
        "RtmInsertInRouteList",
        "RtmInvokeMethod",
        "RtmIsBestRoute",
        "RtmIsMarkedForChangeNotification",
        "RtmLockDestination",
        "RtmLockNextHop",
        "RtmLockRoute",
        "RtmMarkDestForChangeNotification",
        "RtmRegisterEntity",
        "RtmRegisterForChangeNotification",
        "RtmReleaseChangedDests",
        "RtmReleaseDestInfo",
        "RtmReleaseDests",
        "RtmReleaseNextHopInfo",
        "RtmReleaseNextHops",
        "RtmReleaseRouteInfo",
        "RtmReleaseRoutes",
        "RtmUpdateAndUnlockRoute",
    ] {
        let out = std::process::Command::new(&exe)
            .args(["rras_shape_child", case])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        match out {
            Ok(st) if st.code() != Some(0) => crashed.push(case),
            Ok(_) => survived.push(case),
            Err(_) => survived.push(case),
        }
    }
    assert_eq!(crashed.len(), 63, "machine truth: rras crash class exact (correct-shape-verified)");
}

#[test]
fn rras_shape_child() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return;
    }
    unsafe {
        match args[2].as_str() {
            "MprAdminConnectionRemoveQuarantine" => {
                let _ = MprAdminConnectionRemoveQuarantine(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "MprConfigServerInstall" => {
                let _ = MprConfigServerInstall(std::mem::zeroed(), std::mem::zeroed());
            }
            "RasDialDlgA" => {
                let _ = RasDialDlgA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RasDialDlgW" => {
                let _ = RasDialDlgW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RasEntryDlgA" => {
                let _ = RasEntryDlgA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RasEntryDlgW" => {
                let _ = RasEntryDlgW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RasGetAutodialAddressA" => {
                let _ = RasGetAutodialAddressA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RasPhonebookDlgA" => {
                let _ = RasPhonebookDlgA(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RasPhonebookDlgW" => {
                let _ = RasPhonebookDlgW(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmAddNextHop" => {
                let _ = RtmAddNextHop(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmAddRouteToDest" => {
                let _ = RtmAddRouteToDest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmBlockMethods" => {
                let _ = RtmBlockMethods(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmCreateDestEnum" => {
                let _ = RtmCreateDestEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmCreateNextHopEnum" => {
                let _ = RtmCreateNextHopEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmCreateRouteEnum" => {
                let _ = RtmCreateRouteEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmCreateRouteList" => {
                let _ = RtmCreateRouteList(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmCreateRouteListEnum" => {
                let _ = RtmCreateRouteListEnum(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmDeleteEnumHandle" => {
                let _ = RtmDeleteEnumHandle(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmDeleteNextHop" => {
                let _ = RtmDeleteNextHop(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmDeleteRouteList" => {
                let _ = RtmDeleteRouteList(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmDeleteRouteToDest" => {
                let _ = RtmDeleteRouteToDest(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmDeregisterEntity" => {
                let _ = RtmDeregisterEntity(std::mem::zeroed());
            }
            "RtmDeregisterFromChangeNotification" => {
                let _ = RtmDeregisterFromChangeNotification(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmFindNextHop" => {
                let _ = RtmFindNextHop(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetChangeStatus" => {
                let _ = RtmGetChangeStatus(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetChangedDests" => {
                let _ = RtmGetChangedDests(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetDestInfo" => {
                let _ = RtmGetDestInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetEntityInfo" => {
                let _ = RtmGetEntityInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetEntityMethods" => {
                let _ = RtmGetEntityMethods(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetEnumDests" => {
                let _ = RtmGetEnumDests(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetEnumNextHops" => {
                let _ = RtmGetEnumNextHops(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetEnumRoutes" => {
                let _ = RtmGetEnumRoutes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetExactMatchDestination" => {
                let _ = RtmGetExactMatchDestination(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetExactMatchRoute" => {
                let _ = RtmGetExactMatchRoute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetLessSpecificDestination" => {
                let _ = RtmGetLessSpecificDestination(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetListEnumRoutes" => {
                let _ = RtmGetListEnumRoutes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetMostSpecificDestination" => {
                let _ = RtmGetMostSpecificDestination(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetNextHopInfo" => {
                let _ = RtmGetNextHopInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetNextHopPointer" => {
                let _ = RtmGetNextHopPointer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetOpaqueInformationPointer" => {
                let _ = RtmGetOpaqueInformationPointer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetRegisteredEntities" => {
                let _ = RtmGetRegisteredEntities(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetRouteInfo" => {
                let _ = RtmGetRouteInfo(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmGetRoutePointer" => {
                let _ = RtmGetRoutePointer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmHoldDestination" => {
                let _ = RtmHoldDestination(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmIgnoreChangedDests" => {
                let _ = RtmIgnoreChangedDests(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmInsertInRouteList" => {
                let _ = RtmInsertInRouteList(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmInvokeMethod" => {
                let _ = RtmInvokeMethod(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmIsBestRoute" => {
                let _ = RtmIsBestRoute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmIsMarkedForChangeNotification" => {
                let _ = RtmIsMarkedForChangeNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmLockDestination" => {
                let _ = RtmLockDestination(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmLockNextHop" => {
                let _ = RtmLockNextHop(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmLockRoute" => {
                let _ = RtmLockRoute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmMarkDestForChangeNotification" => {
                let _ = RtmMarkDestForChangeNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmRegisterEntity" => {
                let _ = RtmRegisterEntity(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmRegisterForChangeNotification" => {
                let _ = RtmRegisterForChangeNotification(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmReleaseChangedDests" => {
                let _ = RtmReleaseChangedDests(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmReleaseDestInfo" => {
                let _ = RtmReleaseDestInfo(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmReleaseDests" => {
                let _ = RtmReleaseDests(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmReleaseNextHopInfo" => {
                let _ = RtmReleaseNextHopInfo(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmReleaseNextHops" => {
                let _ = RtmReleaseNextHops(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmReleaseRouteInfo" => {
                let _ = RtmReleaseRouteInfo(std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmReleaseRoutes" => {
                let _ = RtmReleaseRoutes(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            "RtmUpdateAndUnlockRoute" => {
                let _ = RtmUpdateAndUnlockRoute(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed());
            }
            _ => {}
        }
    }
}
