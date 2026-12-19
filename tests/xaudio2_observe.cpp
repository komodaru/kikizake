#include <windows.h>
#include <winver.h>
#include <xaudio2.h>
#include <cstdio>
#include <cstring>
#include <vector>

// Only the architecture-specific Windows runtime is selected by the system loader.
using Factory = HRESULT (WINAPI *)(IXAudio2 **, UINT32, XAUDIO2_PROCESSOR);

static bool print_version(HMODULE module) {
    constexpr DWORD path_size = 32768;
    wchar_t path[path_size];
    const DWORD n = GetModuleFileNameW(module, path, path_size);
    if (!n || n >= path_size) return false;
    DWORD ignored = 0;
    const DWORD size = GetFileVersionInfoSizeW(path, &ignored);
    if (!size || size > 1024u * 1024u) return false;
    std::vector<unsigned char> data(size);
    if (!GetFileVersionInfoW(path, 0, size, data.data())) return false;

    void *raw = nullptr;
    UINT length = 0;
    if (!VerQueryValueW(data.data(), L"\\", &raw, &length)
        || !raw || length < sizeof(VS_FIXEDFILEINFO)) return false;
    const auto *version = static_cast<const VS_FIXEDFILEINFO *>(raw);
    if (version->dwSignature != 0xfeef04bdUL) return false;
    std::printf("runtime xaudio2_9.dll %u.%u.%u.%u\n",
        unsigned(HIWORD(version->dwFileVersionMS)), unsigned(LOWORD(version->dwFileVersionMS)),
        unsigned(HIWORD(version->dwFileVersionLS)), unsigned(LOWORD(version->dwFileVersionLS)));
    return true;
}

int main() {
    std::printf("xaudio2-observation-v1 %u\n", unsigned(sizeof(void *) * 8));
    const HMODULE module = LoadLibraryExW(L"xaudio2_9.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!module) {
        const DWORD error = GetLastError();
        std::printf("module missing %lu\ndone\n", error);
        return 0;
    }
    if (!print_version(module)) {
        FreeLibrary(module);
        return 2; // No observation without the resolved runtime version.
    }
    const FARPROC address = GetProcAddress(module, "XAudio2Create");
    Factory create = nullptr;
    static_assert(sizeof address == sizeof create, "incompatible Windows function pointer");
    std::memcpy(&create, &address, sizeof create);
    if (!create) {
        std::puts("factory missing");
    } else {
        IXAudio2 *engine = nullptr;
        const HRESULT hr = create(&engine, 0, XAUDIO2_DEFAULT_PROCESSOR);
        std::printf("factory %08lx object %u\n", static_cast<unsigned long>(hr), engine ? 1u : 0u);
        // No voice, device selection, or playback is part of this observation.
        if (engine && SUCCEEDED(hr)) engine->Release();
    }
    FreeLibrary(module);
    std::puts("done");
    return 0;
}
