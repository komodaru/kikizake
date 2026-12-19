#include <windows.h>
#include <dsound.h>
#include <cstdio>
#include <cstring>

static constexpr unsigned kLimit = 64;
struct Counts { unsigned total, default_aliases; };

static BOOL CALLBACK count_callback(LPGUID guid, LPCWSTR, LPCWSTR, LPVOID context) {
    auto &counts = *static_cast<Counts *>(context);
    if (counts.total == kLimit) return FALSE;
    ++counts.total;
    if (!guid) ++counts.default_aliases;
    return counts.total < kLimit;
}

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
    std::printf("directsound-observation-v1 %u\n", unsigned(sizeof(void *) * 8));
    HMODULE module = LoadLibraryExW(L"dsound.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!module) {
        const DWORD error = GetLastError();
        std::printf("module missing %lu\ndone\n", error);
        return 0;
    }
    auto enumerate = symbol<decltype(&DirectSoundEnumerateW)>(module, "DirectSoundEnumerateW");
    if (!enumerate) std::puts("enumerate missing");
    else {
        Counts counts = {};
        const HRESULT hr = enumerate(count_callback, &counts);
        std::printf("enumerate %08lx callbacks %u default_aliases %u limit_reached %u\n",
                    static_cast<unsigned long>(hr), counts.total, counts.default_aliases,
                    counts.total == kLimit ? 1u : 0u);
    }
    auto create = symbol<decltype(&DirectSoundCreate8)>(module, "DirectSoundCreate8");
    if (!create) std::puts("factory missing");
    else {
        IDirectSound8 *sound = nullptr;
        const HRESULT hr = create(nullptr, &sound, nullptr);
        std::printf("factory %08lx object %u\n", static_cast<unsigned long>(hr), sound ? 1u : 0u);
        if (sound && SUCCEEDED(hr)) sound->Release();
    }
    FreeLibrary(module);
    std::puts("done");
    return 0;
}
