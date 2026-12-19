#include <windows.h>
#include <dcomp.h>
#include <cstdio>
#include <cstring>

// Keep the SDK-selected calling conventions without converting function pointers by cast.
template <class Fn>
static Fn symbol(HMODULE module, const char *name) {
    FARPROC address = GetProcAddress(module, name);
    Fn result = nullptr;
    static_assert(sizeof address == sizeof result, "incompatible Windows function pointer");
    std::memcpy(&result, &address, sizeof result);
    return result;
}

int main() {
    std::printf("directcomposition-observation-v1 %u\n", unsigned(sizeof(void *) * 8));
    const HMODULE module = LoadLibraryExW(L"dcomp.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!module) {
        const DWORD error = GetLastError();
        std::printf("module missing %lu\ndone\n", error);
        return 0;
    }
    const auto create = symbol<decltype(&DCompositionCreateDevice2)>(module, "DCompositionCreateDevice2");
    if (!create) {
        std::puts("factory missing");
    } else {
        void *raw_device = nullptr;
        const HRESULT device_hr = create(nullptr, __uuidof(IDCompositionDesktopDevice), &raw_device);
        std::printf("factory %08lx object %u\n", static_cast<unsigned long>(device_hr), raw_device ? 1u : 0u);
        if (raw_device && SUCCEEDED(device_hr)) {
            auto *device = static_cast<IDCompositionDesktopDevice *>(raw_device);
            // The observation never creates a target, attaches the visual, or commits.
            IDCompositionVisual2 *visual = nullptr;
            const HRESULT visual_hr = device->CreateVisual(&visual);
            std::printf("visual %08lx object %u\n", static_cast<unsigned long>(visual_hr), visual ? 1u : 0u);
            if (visual && SUCCEEDED(visual_hr)) visual->Release();
            device->Release();
        }
    }
    FreeLibrary(module);
    std::puts("done");
    return 0;
}
