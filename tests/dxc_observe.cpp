#include <windows.h>
#include <oleauto.h>
#include <wrl/client.h>
#include <dxcapi.h>
#include <cstdio>
#include <cstring>
#include <cwchar>

using Microsoft::WRL::ComPtr;
#define CHECK(expr) do { if (!(expr)) { std::fprintf(stderr, "DXC check failed at %d\n", __LINE__); return false; } } while (0)

template<class T> static bool make(DxcCreateInstanceProc f, REFCLSID cls, ComPtr<T>& p) {
    return SUCCEEDED(f(cls, __uuidof(T), reinterpret_cast<void **>(p.ReleaseAndGetAddressOf()))) && p.Get();
}

static bool wide_equal(IDxcBlobWide *p, const wchar_t *s) {
    const size_t n = std::wcslen(s);
    if (!p || p->GetStringLength() != n) return false;
    const wchar_t *text = p->GetStringPointer();
    return text && std::wmemcmp(text, s, n) == 0 && text[n] == L'\0';
}

static bool bstr_equal(HRESULT (STDMETHODCALLTYPE IDxcPdbUtils::*fn)(BSTR *),
                       IDxcPdbUtils *p, const wchar_t *s) {
    BSTR value = nullptr;
    const HRESULT hr = (p->*fn)(&value);
    const size_t n = std::wcslen(s);
    const bool ok = SUCCEEDED(hr) && value && SysStringLen(value) == n && std::wmemcmp(value, s, n) == 0;
    SysFreeString(value);
    return ok;
}

static bool observe(DxcCreateInstanceProc f) {
    ComPtr<IDxcUtils> utils;
    CHECK(make(f, CLSID_DxcUtils, utils));
    const unsigned char input[]{0xe3, 0x81, 0x82, 0};
    ComPtr<IDxcBlobEncoding> utf8;
    CHECK(SUCCEEDED(utils->CreateBlob(input, static_cast<UINT32>(sizeof input), DXC_CP_UTF8, utf8.GetAddressOf())) && utf8.Get());
    ComPtr<IDxcBlobUtf16> utf16;
    CHECK(SUCCEEDED(utils->GetBlobAsUtf16(utf8.Get(), utf16.GetAddressOf())));
    CHECK(wide_equal(utf16.Get(), L"\x3042"));
    std::puts("blob utf16 1 3042");

    ComPtr<IDxcCompiler3> compiler;
    CHECK(make(f, CLSID_DxcCompiler, compiler));
    const char src[] = "float4 main() : SV_Target { return float4(1,0,0,1); }\n";
    const DxcBuffer input_shader{src, sizeof src - 1, DXC_CP_UTF8};
    LPCWSTR args[]{L"kikizake_test.hlsl", L"-E", L"main", L"-T", L"ps_6_0", L"-Zi", L"-Fd", L"kikizake_test.pdb"};
    ComPtr<IDxcResult> result;
    CHECK(SUCCEEDED(compiler->Compile(&input_shader, args, static_cast<UINT32>(sizeof args / sizeof args[0]), nullptr, IID_PPV_ARGS(result.GetAddressOf()))) && result.Get());
    HRESULT status = E_FAIL;
    CHECK(SUCCEEDED(result->GetStatus(&status)) && SUCCEEDED(status));

    ComPtr<IDxcBlob> object, pdb;
    CHECK(SUCCEEDED(result->GetOutput(DXC_OUT_OBJECT, IID_PPV_ARGS(object.GetAddressOf()), nullptr)) && object.Get() && object->GetBufferSize());
    CHECK(SUCCEEDED(result->GetOutput(DXC_OUT_PDB, IID_PPV_ARGS(pdb.GetAddressOf()), nullptr)) && pdb.Get() && pdb->GetBufferSize());

    ComPtr<IDxcPdbUtils> v1;
    CHECK(make(f, CLSID_DxcPdbUtils, v1));
    CHECK(SUCCEEDED(v1->Load(pdb.Get())));
    UINT32 n1 = 0;
    CHECK(SUCCEEDED(v1->GetSourceCount(&n1)) && n1 == 1);
    CHECK(bstr_equal(&IDxcPdbUtils::GetEntryPoint, v1.Get(), L"main"));
    CHECK(bstr_equal(&IDxcPdbUtils::GetTargetProfile, v1.Get(), L"ps_6_0"));
    std::printf("pdb v1 sources %u entry main target ps_6_0 full %u\n", n1, v1->IsFullPDB() ? 1u : 0u);

    ComPtr<IDxcPdbUtils2> v2;
    CHECK(make(f, CLSID_DxcPdbUtils, v2));
    CHECK(SUCCEEDED(v2->Load(pdb.Get())));
    UINT32 n2 = 0;
    CHECK(SUCCEEDED(v2->GetSourceCount(&n2)) && n2 == 1);
    ComPtr<IDxcBlobWide> entry, profile;
    CHECK(SUCCEEDED(v2->GetEntryPoint(entry.GetAddressOf())) && wide_equal(entry.Get(), L"main"));
    CHECK(SUCCEEDED(v2->GetTargetProfile(profile.GetAddressOf())) && wide_equal(profile.Get(), L"ps_6_0"));
    std::printf("pdb v2 sources %u entry main target ps_6_0 full %u\n", n2, v2->IsFullPDB() ? 1u : 0u);
    return true;
}

static bool loaded_from(HMODULE module, const wchar_t *expected) {
    wchar_t path[32768];
    constexpr DWORD size = sizeof(path) / sizeof(path[0]);
    const DWORD written = GetModuleFileNameW(module, path, size);
    return written && written < size && CompareStringOrdinal(path, -1, expected, -1, TRUE) == CSTR_EQUAL;
}

int wmain(int argc, wchar_t **argv) {
    if (argc != 3) return 2;
    constexpr DWORD flags = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32;
    HMODULE validator = LoadLibraryExW(argv[1], nullptr, flags);
    if (!validator || !loaded_from(validator, argv[1])) return 3;
    HMODULE dll = LoadLibraryExW(argv[2], nullptr, flags);
    if (!dll || !loaded_from(dll, argv[2])) return 3;

    const FARPROC sym = GetProcAddress(dll, "DxcCreateInstance");
    DxcCreateInstanceProc fn = nullptr;
    static_assert(sizeof sym == sizeof fn);
    std::memcpy(&fn, &sym, sizeof fn);
    std::printf("dxc-observation-v1 %u\n", static_cast<unsigned>(sizeof(void *) * 8));
    const bool ok = fn && observe(fn);
    const bool compiler_released = FreeLibrary(dll) != FALSE;
    const bool validator_released = FreeLibrary(validator) != FALSE;
    if (!ok || !compiler_released || !validator_released) return 4;
    std::puts("done");
    return 0;
}
