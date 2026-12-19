#include <windows.h>
#include <oleauto.h>
#include <wrl/client.h>
#include <dxcapi.h>
#include <cstdio>
#include <cstring>
#include <cwchar>
#include <algorithm>
#include <iterator>
#include <string>
#include <string_view>
#include <vector>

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


struct OwnedBstr {
    BSTR value = nullptr;
    OwnedBstr() = default;
    OwnedBstr(const OwnedBstr&) = delete;
    OwnedBstr& operator=(const OwnedBstr&) = delete;
    ~OwnedBstr() { SysFreeString(value); }
    std::wstring_view view() const {
        return value ? std::wstring_view(value, SysStringLen(value)) : std::wstring_view{};
    }
};

static std::wstring_view basename(std::wstring_view s) {
    const auto p = s.find_last_of(L"/\\");
    return p == s.npos ? s : s.substr(p + 1);
}

static bool v1_detail(IDxcPdbUtils *p, IDxcCompiler3 *c, IDxcResult *r, std::string_view authored) {
    ComPtr<IDxcBlobEncoding> source;
    CHECK(SUCCEEDED(p->GetSource(0, source.GetAddressOf())) && source.Get());
    CHECK(source->GetBufferPointer() && source->GetBufferSize());
    std::string_view actual(static_cast<const char *>(source->GetBufferPointer()), source->GetBufferSize());
    if (!actual.empty() && actual.back() == '\0') actual.remove_suffix(1);
    CHECK(actual == authored);
    OwnedBstr source_name, main_name, name;
    CHECK(SUCCEEDED(p->GetSourceName(0, &source_name.value)) && basename(source_name.view()) == L"kikizake_test.hlsl");
    CHECK(SUCCEEDED(p->GetMainFileName(&main_name.value)) && basename(main_name.view()) == L"kikizake_test.hlsl");
    CHECK(SUCCEEDED(p->GetName(&name.value)) && basename(name.view()) == L"kikizake_test.pdb");
    UINT32 nf = 0, na = 0, np = 0, nd = 0;
    CHECK(SUCCEEDED(p->GetFlagCount(&nf)) && nf > 0 && nf <= 64);
    CHECK(SUCCEEDED(p->GetArgCount(&na)) && na > 0 && na <= 64);
    CHECK(SUCCEEDED(p->GetArgPairCount(&np)) && np > 0 && np <= 64);
    CHECK(SUCCEEDED(p->GetDefineCount(&nd)) && nd > 0 && nd <= 64);
    bool zi = false, od = false, def = false, pair = false;
    for (UINT32 i = 0; i < nf; ++i) {
        OwnedBstr s;
        CHECK(SUCCEEDED(p->GetFlag(i, &s.value)) && s.value);
        zi |= s.view() == L"-Zi";
        od |= s.view() == L"-Od";
    }
    CHECK(zi && od);
    std::vector<std::wstring> args;
    for (UINT32 i = 0; i < na; ++i) {
        OwnedBstr s;
        CHECK(SUCCEEDED(p->GetArg(i, &s.value)) && s.value);
        args.emplace_back(s.view());
    }
    const std::wstring_view wanted_args[]{L"-D", L"KZ_COLOR=1"};
    CHECK(std::search(args.begin(), args.end(), std::begin(wanted_args), std::end(wanted_args),
                      [](const std::wstring& x, std::wstring_view y) { return std::wstring_view(x) == y; }) != args.end());
    for (UINT32 i = 0; i < np; ++i) {
        OwnedBstr k, v;
        CHECK(SUCCEEDED(p->GetArgPair(i, &k.value, &v.value)) && (k.value || v.value));
        pair |= k.view() == L"D" && v.view() == L"KZ_COLOR=1";
    }
    CHECK(pair);
    for (UINT32 i = 0; i < nd; ++i) {
        OwnedBstr s;
        CHECK(SUCCEEDED(p->GetDefine(i, &s.value)) && s.value);
        def |= s.view() == L"KZ_COLOR=1";
    }
    CHECK(def);
    ComPtr<IDxcVersionInfo> version;
    CHECK(SUCCEEDED(p->GetVersionInfo(version.GetAddressOf())) && version.Get());
    UINT32 major = 0, minor = 0;
    CHECK(SUCCEEDED(version->GetVersion(&major, &minor)) && major > 0);
    ComPtr<IDxcBlob> hash, compiler_hash;
    CHECK(SUCCEEDED(p->GetHash(hash.GetAddressOf())) && hash.Get() && hash->GetBufferPointer());
    CHECK(SUCCEEDED(r->GetOutput(DXC_OUT_SHADER_HASH, IID_PPV_ARGS(compiler_hash.GetAddressOf()), nullptr))
          && compiler_hash.Get() && compiler_hash->GetBufferPointer());
    CHECK(hash->GetBufferSize() == sizeof(DxcShaderHash) && compiler_hash->GetBufferSize() == sizeof(DxcShaderHash));
    CHECK(std::memcmp(hash->GetBufferPointer(), compiler_hash->GetBufferPointer(), sizeof(DxcShaderHash)) == 0);
    ComPtr<IDxcBlob> full;
    ComPtr<IDxcResult> compiled;
    DxcArgPair pairs[]{ {L"D", L"KZ_COLOR=2"} };
    CHECK(p->SetCompiler(c) == E_NOTIMPL);
    CHECK(p->OverrideArgs(pairs, 1u) == E_NOTIMPL);
    CHECK(p->OverrideRootSignature(L"RootFlags(0)") == E_NOTIMPL);
    CHECK(p->CompileForFullPDB(compiled.GetAddressOf()) == E_NOTIMPL && !compiled.Get());
    CHECK(p->GetFullPDB(full.GetAddressOf()) == E_NOTIMPL && !full.Get());
    std::printf("pdb v1 metadata %u %u %u %u %u %u\n", nf, na, np, nd, major, minor);
    std::puts("pdb v1 unsupported 80004001");
    return true;
}

static bool observe_utf16(DxcCreateInstanceProc f) {
    ComPtr<IDxcUtils> utils;
    CHECK(make(f, CLSID_DxcUtils, utils));
    const unsigned char input[]{0xe3, 0x81, 0x82, 0};
    ComPtr<IDxcBlobEncoding> utf8;
    CHECK(SUCCEEDED(utils->CreateBlob(input, static_cast<UINT32>(sizeof input), DXC_CP_UTF8, utf8.GetAddressOf())) && utf8.Get());
    ComPtr<IDxcBlobUtf16> utf16;
    CHECK(SUCCEEDED(utils->GetBlobAsUtf16(utf8.Get(), utf16.GetAddressOf())));
    CHECK(wide_equal(utf16.Get(), L"\x3042"));
    std::puts("blob utf16 1 3042");
    return true;
}

static bool observe_shader(DxcCreateInstanceProc f, bool pdb_checks) {
    ComPtr<IDxcCompiler3> compiler;
    CHECK(make(f, CLSID_DxcCompiler, compiler));
    const char src[] = "float4 main() : SV_Target { return float4(KZ_COLOR,0,0,1); }\n";
    const DxcBuffer input_shader{src, sizeof src - 1, DXC_CP_UTF8};
    LPCWSTR args[]{L"kikizake_test.hlsl", L"-E", L"main", L"-T", L"ps_6_0", L"-Zi", L"-Od", L"-D", L"KZ_COLOR=1", L"-Fd", L"kikizake_test.pdb"};
    ComPtr<IDxcResult> result;
    CHECK(SUCCEEDED(compiler->Compile(&input_shader, args, static_cast<UINT32>(sizeof args / sizeof args[0]), nullptr, IID_PPV_ARGS(result.GetAddressOf()))) && result.Get());
    HRESULT status = E_FAIL;
    CHECK(SUCCEEDED(result->GetStatus(&status)) && SUCCEEDED(status));

    ComPtr<IDxcBlob> object, pdb;
    CHECK(SUCCEEDED(result->GetOutput(DXC_OUT_OBJECT, IID_PPV_ARGS(object.GetAddressOf()), nullptr)) && object.Get() && object->GetBufferSize());
    CHECK(object->GetBufferPointer() && object->GetBufferSize() >= 4
          && std::memcmp(object->GetBufferPointer(), "DXBC", 4) == 0);
    std::puts("shader object 1");
    if (!pdb_checks) return true;
    CHECK(SUCCEEDED(result->GetOutput(DXC_OUT_PDB, IID_PPV_ARGS(pdb.GetAddressOf()), nullptr)) && pdb.Get() && pdb->GetBufferSize());

    ComPtr<IDxcPdbUtils> v1;
    CHECK(make(f, CLSID_DxcPdbUtils, v1));
    CHECK(SUCCEEDED(v1->Load(pdb.Get())));
    UINT32 n1 = 0;
    CHECK(SUCCEEDED(v1->GetSourceCount(&n1)) && n1 == 1);
    CHECK(bstr_equal(&IDxcPdbUtils::GetEntryPoint, v1.Get(), L"main"));
    CHECK(bstr_equal(&IDxcPdbUtils::GetTargetProfile, v1.Get(), L"ps_6_0"));
    CHECK(v1->IsFullPDB());
    std::puts("pdb v1 1");

    CHECK(v1_detail(v1.Get(), compiler.Get(), result.Get(), std::string_view(src, sizeof src - 1)));

    ComPtr<IDxcPdbUtils2> v2;
    CHECK(make(f, CLSID_DxcPdbUtils, v2));
    CHECK(SUCCEEDED(v2->Load(pdb.Get())));
    UINT32 n2 = 0;
    CHECK(SUCCEEDED(v2->GetSourceCount(&n2)) && n2 == 1);
    ComPtr<IDxcBlobWide> entry, profile;
    CHECK(SUCCEEDED(v2->GetEntryPoint(entry.GetAddressOf())) && wide_equal(entry.Get(), L"main"));
    CHECK(SUCCEEDED(v2->GetTargetProfile(profile.GetAddressOf())) && wide_equal(profile.Get(), L"ps_6_0"));
    CHECK(v2->IsFullPDB());
    std::puts("pdb v2 1");
    return true;
}

static bool loaded_from(HMODULE module, const wchar_t *expected) {
    wchar_t path[32768];
    constexpr DWORD size = sizeof(path) / sizeof(path[0]);
    const DWORD written = GetModuleFileNameW(module, path, size);
    return written && written < size && CompareStringOrdinal(path, -1, expected, -1, TRUE) == CSTR_EQUAL;
}

int wmain(int argc, wchar_t **argv) {
    if (argc != 4) return 2;
    const std::wstring_view test(argv[3]);
    if (test != L"shader" && test != L"utf16" && test != L"pdb") return 2;
    constexpr DWORD flags = LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32;
    HMODULE validator = LoadLibraryExW(argv[1], nullptr, flags);
    if (!validator || !loaded_from(validator, argv[1])) return 3;
    HMODULE dll = LoadLibraryExW(argv[2], nullptr, flags);
    if (!dll || !loaded_from(dll, argv[2])) return 3;

    const FARPROC sym = GetProcAddress(dll, "DxcCreateInstance");
    DxcCreateInstanceProc fn = nullptr;
    static_assert(sizeof sym == sizeof fn);
    std::memcpy(&fn, &sym, sizeof fn);
    std::printf("dxc test %u\n", static_cast<unsigned>(sizeof(void *) * 8));
    const bool ok = fn && (test == L"utf16" ? observe_utf16(fn) : observe_shader(fn, test == L"pdb"));
    const bool compiler_released = FreeLibrary(dll) != FALSE;
    const bool validator_released = FreeLibrary(validator) != FALSE;
    if (!ok || !compiler_released || !validator_released) return 4;
    std::puts("done");
    return 0;
}
