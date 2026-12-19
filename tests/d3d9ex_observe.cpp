#include <windows.h>
#include <d3d9.h>
#include <cstdio>
#include <cstring>

static_assert(sizeof(void *) == 4 || sizeof(void *) == 8, "unexpected Windows pointer size");

int main() {
    std::printf("d3d9ex-observation-v1 %u\n", unsigned(sizeof(void *) * 8));
    HMODULE module = LoadLibraryExW(L"d3d9.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!module) {
        std::printf("module missing %lu\ndone\n", GetLastError());
        return 0;
    }
    FARPROC addr = GetProcAddress(module, "Direct3DCreate9Ex");
    if (!addr) {
        const DWORD error = GetLastError();
        FreeLibrary(module);
        std::printf("factory missing %lu\ndone\n", error);
        return 0;
    }
    decltype(&Direct3DCreate9Ex) create = nullptr;
    static_assert(sizeof(create) == sizeof(addr), "incompatible Windows function pointer");
    std::memcpy(&create, &addr, sizeof(create));
    IDirect3D9Ex *factory = nullptr;
    HRESULT hr = create(D3D_SDK_VERSION, &factory);
    std::printf("factory %08lx object %u\n", static_cast<unsigned long>(hr), factory ? 1u : 0u);
    if (SUCCEEDED(hr) && factory) {
        const UINT count = factory->GetAdapterCount();
        std::printf("adapters %u\n", count);
        if (count) {
            D3DDISPLAYMODEEX mode = {};
            mode.Size = static_cast<UINT>(sizeof(mode));
            D3DDISPLAYROTATION rotation = D3DDISPLAYROTATION_IDENTITY;
            hr = factory->GetAdapterDisplayModeEx(0, &mode, &rotation);
            std::printf("mode %08lx", static_cast<unsigned long>(hr));
            if (SUCCEEDED(hr))
                std::printf(" %u %u %u %u %u %u", mode.Width, mode.Height, mode.RefreshRate,
                            static_cast<unsigned>(mode.Format), static_cast<unsigned>(mode.ScanLineOrdering),
                            static_cast<unsigned>(rotation));
            std::puts("");
        }
        factory->Release();
    }
    FreeLibrary(module);
    std::puts("done");
    return 0;
}
