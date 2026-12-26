#include "core.h"
#define WIDL_C_INLINE_WRAPPERS
#include "rootsig.h"
/* Root signatures without a device: d3d12.dll's serializers, what they say of a description they
 * refuse, and its deserializers. d3d12.dll is loaded by the first case that asks.
 *
 * A description is <version> <flags> <parameter>...:
 *   c <register> <space> <values> <visibility>          32-bit constants
 *   cbv|srv|uav <register> <space> <visibility> <flags> a root descriptor (flags: from 1.1)
 *   t <visibility> <ranges> then per range <type> <descriptors> <base> <space> <offset> <flags>
 *   p <type> <visibility>                                a parameter of that type, all else 0
 *   s <filter> <register> <space> <visibility>           a static sampler (wrap, LOD 0..max)
 *   S <filter> <address u v w> <bias bits> <anisotropy> <comparison> <border> <min lod bits>
 *     <max lod bits> <register> <space> <visibility>     a static sampler in full
 *   S1 <the 13 of S> <flags>                             one with flags (version 3, which is 1.2) */

static char **rt;
static int rn;
static UINT word(int i) {
    if (i >= rn) { bad = 1; return 0; }
    char *e;
    UINT v = rt[i][0] == '-' ? (UINT)strtol(rt[i], &e, 0) : (UINT)strtoul(rt[i], &e, 0);
    if (*e) bad = 1;
    return v;
}
static int at(int i, const char *s) { return i < rn && !strcmp(rt[i], s); }

void kz_root_read(struct kz_root *r, char **t, int n, int first) {
    rt = t;
    rn = n;
    UINT np = 0, ns = 0, nr = 0;
    memset(r, 0, sizeof *r);
    UINT version = word(first), flags = word(first + 1);
    int i = first + 2;
    while (i < rn && !bad) {
        int sampler = at(i, "s") ? 4 : at(i, "S") ? 13 : at(i, "S1") ? 14 : 0;
        if (sampler) {
            if (ns == RSP) { bad = 1; return; }
            UINT w[14] = { 0, 1, 1, 1, 0, 16, 1, 0, 0, 0x7f7fffff, 0, 0, 0, 0 };
            if (sampler == 4) {
                w[0] = word(i + 1); w[10] = word(i + 2); w[11] = word(i + 3); w[12] = word(i + 4);
            } else {
                for (int k = 0; k < sampler; k++) w[k] = word(i + 1 + k);
            }
            memcpy(&r->s1[ns], w, sizeof w);
            memcpy(&r->s0[ns++], w, 13 * sizeof *w);
            i += 1 + sampler;
            continue;
        }
        if (np == RSP) { bad = 1; return; }
        D3D12_ROOT_PARAMETER *a = &r->p0[np];
        D3D12_ROOT_PARAMETER1 *b = &r->p1[np];
        if (at(i, "c")) {
            a->ParameterType = b->ParameterType = D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS;
            a->Constants.ShaderRegister = b->Constants.ShaderRegister = word(i + 1);
            a->Constants.RegisterSpace = b->Constants.RegisterSpace = word(i + 2);
            a->Constants.Num32BitValues = b->Constants.Num32BitValues = word(i + 3);
            a->ShaderVisibility = b->ShaderVisibility = word(i + 4);
            i += 5;
        } else if (at(i, "cbv") || at(i, "srv") || at(i, "uav")) {
            a->ParameterType = b->ParameterType = at(i, "cbv") ? D3D12_ROOT_PARAMETER_TYPE_CBV : at(i, "srv") ? D3D12_ROOT_PARAMETER_TYPE_SRV : D3D12_ROOT_PARAMETER_TYPE_UAV;
            a->Descriptor.ShaderRegister = b->Descriptor.ShaderRegister = word(i + 1);
            a->Descriptor.RegisterSpace = b->Descriptor.RegisterSpace = word(i + 2);
            a->ShaderVisibility = b->ShaderVisibility = word(i + 3);
            b->Descriptor.Flags = word(i + 4);
            i += 5;
        } else if (at(i, "p")) {
            a->ParameterType = b->ParameterType = word(i + 1);
            a->ShaderVisibility = b->ShaderVisibility = word(i + 2);
            /* (the types 0 to 4 have their own words: a table without its ranges would be read) */
            if (word(i + 1) <= D3D12_ROOT_PARAMETER_TYPE_UAV) bad = 1;
            i += 3;
        } else if (at(i, "t")) {
            UINT k, count = word(i + 2);
            if (count > RSR || nr + count > RSR) { bad = 1; return; }
            a->ParameterType = b->ParameterType = D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE;
            a->ShaderVisibility = b->ShaderVisibility = word(i + 1);
            a->DescriptorTable.NumDescriptorRanges = b->DescriptorTable.NumDescriptorRanges = count;
            a->DescriptorTable.pDescriptorRanges = &r->r0[nr];
            b->DescriptorTable.pDescriptorRanges = &r->r1[nr];
            for (k = 0; k < count; k++) {
                int j = i + 3 + 6 * k;
                D3D12_DESCRIPTOR_RANGE x = { word(j), word(j + 1), word(j + 2), word(j + 3), word(j + 4) };
                D3D12_DESCRIPTOR_RANGE1 y = { word(j), word(j + 1), word(j + 2), word(j + 3), word(j + 5), word(j + 4) };
                r->r0[nr] = x;
                r->r1[nr++] = y;
            }
            i += 3 + 6 * count;
        } else { bad = 1; return; }
        np++;
    }
    if (bad) return;
    r->desc.Version = version;
    if (version == 2 || version == 3) {
        /* (1.2's description differs from 1.1's in its samplers only) */
        D3D12_ROOT_SIGNATURE_DESC1 x = { np, np ? r->p1 : NULL, ns, !ns ? NULL : version == 3 ? (const D3D12_STATIC_SAMPLER_DESC *)r->s1 : r->s0, flags };
        r->desc.Desc_1_1 = x;
    } else {
        D3D12_ROOT_SIGNATURE_DESC x = { np, np ? r->p0 : NULL, ns, ns ? r->s0 : NULL, flags };
        r->desc.Desc_1_0 = x;
    }
}

static FARPROC proc12(const char *name) {
    static HMODULE m;
    if (!m) m = LoadLibraryA("d3d12.dll");
    return m ? GetProcAddress(m, name) : NULL;
}

/* what an out pointer that held UNSET holds after the call */
#define UNSET ((void *)(ULONG_PTR)1)
static const char *left(void *p) { return p == UNSET ? "kept" : p ? "made" : "null"; }

static HRESULT serialize(int old, const D3D12_VERSIONED_ROOT_SIGNATURE_DESC *d, UINT version, ID3DBlob **blob, ID3DBlob **err) {
    HRESULT (WINAPI *newer)(const D3D12_VERSIONED_ROOT_SIGNATURE_DESC *, ID3DBlob **, ID3DBlob **) = (void *)proc12("D3D12SerializeVersionedRootSignature");
    HRESULT (WINAPI *older)(const D3D12_ROOT_SIGNATURE_DESC *, D3D_ROOT_SIGNATURE_VERSION, ID3DBlob **, ID3DBlob **) = (void *)proc12("D3D12SerializeRootSignature");
    return old ? older(d ? &d->Desc_1_0 : NULL, version, blob, err) : newer(d, blob, err);
}

/* rootser12 <old|new> <desc|null> <blob|null> <error|null> <description>: the description by
 * D3D12SerializeRootSignature (old: the version is its argument, the description 1.0's) or
 * D3D12SerializeVersionedRootSignature, each pointer given or NULL. "ser hr <hr> blob <left>
 * error <left>" (kept, null or made), the blob made as "ser <hex>", the error blob's text as
 * "ser says <bytes> <text>" (its newline as \n, its terminator counted) */
static void op_ser(void) {
    static struct kz_root r;
    int old = is(1, "old");
    if ((!old && !is(1, "new")) || (!is(2, "desc") && !is(2, "null")) || (!is(3, "blob") && !is(3, "null")) || (!is(4, "error") && !is(4, "null"))) { bad = 1; return; }
    kz_root_read(&r, tok, ntok, 5);
    if (bad) return;
    /* (D3D12SerializeRootSignature reads 1.0's structures whatever version it is given) */
    if (old && (r.desc.Version == 2 || r.desc.Version == 3) && ntok > 7) { bad = 1; return; }
    if (!proc12("D3D12SerializeVersionedRootSignature") || !proc12("D3D12SerializeRootSignature")) { out("ser none\n"); return; }
    ID3DBlob *blob = UNSET, *err = UNSET;
    HRESULT hr = serialize(old, is(2, "desc") ? &r.desc : NULL, r.desc.Version, is(3, "blob") ? &blob : NULL, is(4, "error") ? &err : NULL);
    out("ser hr %08lx blob %s error %s\n", hr, left(blob), left(err));
    if (blob && blob != UNSET) {
        out("ser ");
        out_hex(ID3D10Blob_GetBufferPointer(blob), (int)ID3D10Blob_GetBufferSize(blob));
        ID3D10Blob_Release(blob);
    }
    if (err && err != UNSET) {
        const char *s = ID3D10Blob_GetBufferPointer(err);
        SIZE_T n = ID3D10Blob_GetBufferSize(err);
        out("ser says %lx ", (unsigned long)n);
        for (SIZE_T k = 0; k + 1 < n; k++) out(s[k] == '\n' ? "\\n" : "%c", s[k]);
        out("\n");
        ID3D10Blob_Release(err);
    }
}

/* a description a deserializer gave: "<name> <version> flags <flags> parameters <n> <null|set>
 * samplers <n> <null|set>", then a line a parameter, range and sampler */
static const char *set(const void *p) { return p ? "set" : "null"; }
static void put_desc(const char *name, const D3D12_ROOT_SIGNATURE_DESC1 *d, UINT version) {
    out("%s %x flags %x parameters %x %s samplers %x %s\n", name, version, d->Flags, d->NumParameters, set(d->pParameters), d->NumStaticSamplers, set(d->pStaticSamplers));
    for (UINT i = 0; i < d->NumParameters; i++) {
        /* (1.0's parameters are 1.1's without the descriptors' flags, in a structure as large) */
        const D3D12_ROOT_PARAMETER1 *p = &d->pParameters[i];
        out(" parameter %x visibility %x", p->ParameterType, p->ShaderVisibility);
        if (p->ParameterType == D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE) {
            UINT n = p->DescriptorTable.NumDescriptorRanges, size = version == 1 ? 5 : 6;
            const UINT *w = (const UINT *)p->DescriptorTable.pDescriptorRanges;
            out(" ranges %x %s\n", n, set(w));
            for (UINT k = 0; k < n; k++, w += size) {
                out("  range");
                for (UINT j = 0; j < size; j++) out(" %x", w[j]);
                out("\n");
            }
        } else if (p->ParameterType == D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS) {
            out(" constants %x %x %x\n", p->Constants.ShaderRegister, p->Constants.RegisterSpace, p->Constants.Num32BitValues);
        } else {
            out(" descriptor %x %x", p->Descriptor.ShaderRegister, p->Descriptor.RegisterSpace);
            if (version != 1) out(" flags %x", p->Descriptor.Flags);
            out("\n");
        }
    }
    const UINT *w = (const UINT *)d->pStaticSamplers;
    for (UINT i = 0, size = version == 3 ? 14 : 13; i < d->NumStaticSamplers; i++, w += size) {
        out(" sampler");
        for (UINT j = 0; j < size; j++) out(" %x", w[j]);
        out("\n");
    }
}

/* whether a container's one part at 36 is an RTS0 part whose parameter headers lie outside it:
 * the deserializers fault on it, so such a line is bad */
static int faults(const UINT *w, UINT size) {
    if (size < 44 + 24 || w[8] != 36 || memcmp(&w[9], "RTS0", 4) || w[10] < 24 || !w[12]) return 0;
    /* (compared as Windows compares: addresses, which wrap in a 32-bit process) */
    return w[12] > 1000 || (SIZE_T)w[13] + 12 * w[12] > w[10];
}

#define BEFORE 0x4000 /* words of zeros before a blob */
/* rootread12 <blob hex>...: D3D12CreateRootSignatureDeserializer and
 * D3D12CreateVersionedRootSignatureDeserializer of the bytes the tokens spell, each asked for its
 * interface ("read old|new hr <hr> <left>") and for IUnknown ("... unknown hr <hr> <left>");
 * the descriptions they give, the versioned one's own and those at versions 0 to 4 */
static void op_read(void) {
    /* (an offset that wraps in a 32-bit process is read before the blob, and a part may end past
     * it: zeros on both sides, so what is read there does not depend on the process) */
    static UINT room[BEFORE + 512 + 64], *words = room + BEFORE;
    unsigned char *b = (unsigned char *)words;
    memset(room, 0, sizeof room);
    UINT n = 0;
    for (int i = 1; i < ntok; i++)
        for (const char *s = tok[i]; *s; s += 2) {
            char two[3] = { s[0], s[1], 0 }, *e;
            if (n == 2048) { bad = 1; return; }
            b[n++] = (unsigned char)strtoul(two, &e, 16);
            if (e != two + 2) { bad = 1; return; }
        }
    if (faults(words, n)) { bad = 1; return; }
    HRESULT (WINAPI *older)(const void *, SIZE_T, REFIID, void **) = (void *)proc12("D3D12CreateRootSignatureDeserializer");
    HRESULT (WINAPI *newer)(const void *, SIZE_T, REFIID, void **) = (void *)proc12("D3D12CreateVersionedRootSignatureDeserializer");
    if (!older || !newer) { out("read none\n"); return; }
    void *p = UNSET;
    HRESULT hr = older(b, n, &IID_IUnknown, &p);
    out("read old unknown hr %08lx %s\n", hr, left(p));
    p = UNSET;
    hr = newer(b, n, &IID_IUnknown, &p);
    out("read new unknown hr %08lx %s\n", hr, left(p));
    ID3D12RootSignatureDeserializer *o = UNSET;
    hr = older(b, n, &IID_ID3D12RootSignatureDeserializer, (void **)&o);
    out("read old hr %08lx %s\n", hr, left(o));
    if (SUCCEEDED(hr)) {
        put_desc("old", (const D3D12_ROOT_SIGNATURE_DESC1 *)ID3D12RootSignatureDeserializer_GetRootSignatureDesc(o), 1);
        ID3D12RootSignatureDeserializer_Release(o);
    }
    ID3D12VersionedRootSignatureDeserializer *v = UNSET;
    hr = newer(b, n, &IID_ID3D12VersionedRootSignatureDeserializer, (void **)&v);
    out("read new hr %08lx %s\n", hr, left(v));
    if (FAILED(hr)) return;
    const D3D12_VERSIONED_ROOT_SIGNATURE_DESC *own = ID3D12VersionedRootSignatureDeserializer_GetUnconvertedRootSignatureDesc(v);
    out("own %x\n", own->Version);
    for (UINT version = 0; version <= 4; version++) {
        const D3D12_VERSIONED_ROOT_SIGNATURE_DESC *d = UNSET;
        hr = ID3D12VersionedRootSignatureDeserializer_GetRootSignatureDescAtVersion(v, version, &d);
        out("at %x hr %08lx %s\n", version, hr, d == own ? "own" : left((void *)d));
        if (SUCCEEDED(hr)) put_desc("desc", &d->Desc_1_1, d->Version);
    }
    ID3D12VersionedRootSignatureDeserializer_Release(v);
}

static const struct kz_op ops[] = {
    { "rootser12", op_ser },
    { "rootread12", op_read },
    { 0 },
};
const struct kz_api d3d12root_api = { "d3d12root", ops, NULL };
