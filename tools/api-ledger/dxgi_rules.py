"""DXGI bindings backed by the existing d3d11dxgi Windows cases."""

RULES = {
    "d3d11dxgi": [
        ("sc11", r"sc11 =", "IDXGIFactory2_CreateSwapChainForHwnd IDXGISwapChain1_GetDesc1"),
        ("sc11", r"sc11 hr", "IDXGIFactory2_CreateSwapChainForHwnd"),
        ("sc11buf", r"sc11buf (?:=|hr)", "IDXGISwapChain1_GetBuffer"),
        ("sc11present", "present hr", "IDXGISwapChain1_Present"),
        ("sc11present", r"present hr [0-9a-fA-F]+ index", "IDXGISwapChain3_GetCurrentBackBufferIndex"),
        ("sc11present1", "present1 hr", "IDXGISwapChain1_Present1"),
        ("sc11present1", r"present1 hr [0-9a-fA-F]+ index", "IDXGISwapChain3_GetCurrentBackBufferIndex"),
        ("sc11count", "count hr", "IDXGISwapChain1_GetLastPresentCount"),
        ("sc11stats", "stats hr", "IDXGISwapChain1_GetFrameStatistics"),
        ("sc11resize", r"resize =", "IDXGISwapChain1_ResizeBuffers IDXGISwapChain1_GetDesc1"),
        ("sc11resize", "resize hr", "IDXGISwapChain1_ResizeBuffers"),
        ("sc11output", "output hr", "IDXGISwapChain1_GetContainingOutput"),
        (
            "sc11full",
            r"full hr [0-9a-fA-F]+ get",
            "IDXGISwapChain1_SetFullscreenState IDXGISwapChain1_GetFullscreenState",
        ),
        ("sc11target", "target hr", "IDXGISwapChain1_ResizeTarget"),
        ("modes", r"modes(?: hr)?", "IDXGIOutput_GetDisplayModeList"),
        ("closest", r"closest (?:=|hr)", "IDXGIOutput_FindClosestMatchingMode"),
        ("km 0 acquire", "km hr", "IDXGIKeyedMutex_AcquireSync"),
        ("km 1 acquire", "km hr", "IDXGIKeyedMutex_AcquireSync"),
        ("km 0 release", "km hr", "IDXGIKeyedMutex_ReleaseSync"),
        ("km 1 release", "km hr", "IDXGIKeyedMutex_ReleaseSync"),
        ("getdc", "getdc hr", "IDXGISurface1_GetDC"),
        ("releasedc", "releasedc hr", "IDXGISurface1_ReleaseDC"),
    ],
}
