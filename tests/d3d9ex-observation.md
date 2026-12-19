# Optional Direct3D 9Ex Windows observation

This diagnostic runs only on the first attempt of a same-repository draft
pull request from `dot/d3d9ex-observation`, in the existing x86/x64 MSVC jobs.
It builds with the installed Microsoft Windows SDK, loads only the system
`d3d9.dll`, calls the ordinary `Direct3DCreate9Ex` factory, then queries
adapter 0's display mode only if an adapter exists. It creates no device
or window, installs nothing and does not require a GPU.

Each architecture uploads the original stdout and the validated JSON receipt
with its exact tested checkout and PR head. Missing library/export, an
actual returned error, and no available adapter remain separate states.
Incomplete, contradictory or wrong-architecture output is rejected.
A result is an observation of the selected API only, not graphics support
or parity. The older incomplete x86 probe is untouched: its exit 139
capture is not credited; no historical x64 capture was found.
