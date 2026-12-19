# Native DXC integration tests

On Windows, open the matching MSVC developer shell and run
`python -B tools/ci/dxc_observe.py x86` or `python -B tools/ci/dxc_observe.py x64`
from the repository root. This uses the repo's Rust toolchain, and downloads
the official DXC v1.10.2611 archive only into a temporary directory after selecting
a fixed download URL. It verifies the pinned archive size and SHA-256 before
reading any members, and verifies the architecture and loaded paths of both DLLs.
It does not install DXC system-wide or use a GPU.

The compiler test verifies a real pixel shader object. The encoding test verifies
UTF-16 conversion. The PDB test reads independently created v1 and v2 instances
with the pinned compiler's PDB input, and checks the v1 source, arguments and shader
hash. Five legacy v1 operations are exercised as explicit `E_NOTIMPL` contract
tests. They are not working feature implementations. The ledger records test
presence, not measured graphics behavior or exhaustiveness.
