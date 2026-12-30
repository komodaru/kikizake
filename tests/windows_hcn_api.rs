#![cfg(windows)]
#![allow(non_snake_case, non_upper_case_globals, unused_mut, unused_variables, clippy::all)]
// System.HostComputeNetwork (43) — host-compute-network validation tiers exact:
// invalid-param 0x80070057 dominant 23 / null-ptr 0x80004003 14 / null-length 0x800706f4 5.
// zero crash cases — computenetwork.dll validates every null shape.

use windows_sys::Win32::System::HostComputeNetwork::*;

#[test]
fn hcn_validation_surface_exact() {
    unsafe {
        assert_eq!(HcnCloseEndpoint(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnCloseEndpoint null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnCloseGuestNetworkService(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnCloseGuestNetworkService null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnCloseLoadBalancer(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnCloseLoadBalancer null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnCloseNamespace(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnCloseNamespace null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnCloseNetwork(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnCloseNetwork null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnCreateEndpoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnCreateEndpoint null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnCreateGuestNetworkService(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnCreateGuestNetworkService null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnCreateLoadBalancer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnCreateLoadBalancer null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnCreateNamespace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnCreateNamespace null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnCreateNetwork(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnCreateNetwork null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnDeleteEndpoint(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: HcnDeleteEndpoint null-shape outcome 0x800706f4 exact (ctypes-probed)");
        assert_eq!(HcnDeleteGuestNetworkService(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: HcnDeleteGuestNetworkService null-shape outcome 0x800706f4 exact (ctypes-probed)");
        assert_eq!(HcnDeleteLoadBalancer(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: HcnDeleteLoadBalancer null-shape outcome 0x800706f4 exact (ctypes-probed)");
        assert_eq!(HcnDeleteNamespace(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: HcnDeleteNamespace null-shape outcome 0x800706f4 exact (ctypes-probed)");
        assert_eq!(HcnDeleteNetwork(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x800706f4, "machine truth: HcnDeleteNetwork null-shape outcome 0x800706f4 exact (ctypes-probed)");
        assert_eq!(HcnEnumerateEndpoints(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnEnumerateEndpoints null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnEnumerateGuestNetworkPortReservations(std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnEnumerateGuestNetworkPortReservations null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnEnumerateLoadBalancers(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnEnumerateLoadBalancers null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnEnumerateNamespaces(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnEnumerateNamespaces null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnEnumerateNetworks(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnEnumerateNetworks null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnModifyEndpoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnModifyEndpoint null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnModifyGuestNetworkService(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnModifyGuestNetworkService null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnModifyLoadBalancer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnModifyLoadBalancer null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnModifyNamespace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnModifyNamespace null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnModifyNetwork(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnModifyNetwork null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnOpenEndpoint(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnOpenEndpoint null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnOpenLoadBalancer(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnOpenLoadBalancer null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnOpenNamespace(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnOpenNamespace null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnOpenNetwork(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnOpenNetwork null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnQueryEndpointAddresses(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnQueryEndpointAddresses null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnQueryEndpointProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnQueryEndpointProperties null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnQueryEndpointStats(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnQueryEndpointStats null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnQueryLoadBalancerProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnQueryLoadBalancerProperties null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnQueryNamespaceProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnQueryNamespaceProperties null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnQueryNetworkProperties(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnQueryNetworkProperties null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnRegisterGuestNetworkServiceCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnRegisterGuestNetworkServiceCallback null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnRegisterServiceCallback(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnRegisterServiceCallback null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnReleaseGuestNetworkServicePortReservationHandle(std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnReleaseGuestNetworkServicePortReservationHandle null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnReserveGuestNetworkServicePort(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnReserveGuestNetworkServicePort null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnReserveGuestNetworkServicePortRange(std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed(), std::mem::zeroed()) as u32, 0x80070057, "machine truth: HcnReserveGuestNetworkServicePortRange null-shape outcome 0x80070057 exact (ctypes-probed)");
        assert_eq!(HcnUnregisterGuestNetworkServiceCallback(std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnUnregisterGuestNetworkServiceCallback null-shape outcome 0x80004003 exact (ctypes-probed)");
        assert_eq!(HcnUnregisterServiceCallback(std::mem::zeroed()) as u32, 0x80004003, "machine truth: HcnUnregisterServiceCallback null-shape outcome 0x80004003 exact (ctypes-probed)");
    }
}

#[test]
fn hcn_validation_surface_positional() {
    unsafe {
        let vv_hcnfreeguestnetworkportreservations = HcnFreeGuestNetworkPortReservations(std::mem::zeroed());
        let _ = vv_hcnfreeguestnetworkportreservations; // machine truth: null-shape outcome 2835956896 (ctypes-probed)
    }
}

