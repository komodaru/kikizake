/* root signature descriptions read from a line's tokens (runner/d3d12root.c), for the modules that
 * serialize them */
#include <d3d12.h>
#define RSP 64
#define RSR 32
/* D3D12_STATIC_SAMPLER_DESC1 (version 1.2's, past mingw-w64's d3d12.h) */
struct kz_sampler1 { D3D12_STATIC_SAMPLER_DESC old; UINT flags; };
/* a description of one version and everything it points to */
struct kz_root {
    D3D12_VERSIONED_ROOT_SIGNATURE_DESC desc;
    D3D12_ROOT_PARAMETER p0[RSP];
    D3D12_ROOT_PARAMETER1 p1[RSP];
    D3D12_DESCRIPTOR_RANGE r0[RSR];
    D3D12_DESCRIPTOR_RANGE1 r1[RSR];
    D3D12_STATIC_SAMPLER_DESC s0[RSP];
    struct kz_sampler1 s1[RSP];
};
/* the tokens t[at] (version), t[at + 1] (flags) and the parameters after them into r, or bad */
void kz_root_read(struct kz_root *r, char **t, int n, int at);
