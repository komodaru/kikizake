# Windows metadata inputs

These gzip-compressed `.winmd` files are test-only inputs for
`windows-bindgen` when the contract-test binding crate is built. They are not
linked into kikizake.

- `Windows.Win32.winmd.gz` and `Microsoft.Direct3D.D3D12.winmd.gz` come from
  `microsoft.windows.sdk.win32metadata` `71.0.45-preview`, the same package
  pinned by `tools/api-ledger/metadata.json` (package SHA-256
  `c26f8ac7190dcd5599d074b534c5e2c1860cca84e107a63090ac22aceb7ad556`).
  `sdk_license.txt` is the license file from that package.
- `Windows.winmd.gz` is the Windows Runtime metadata input bundled with
  `windows-bindgen` `0.61.1`. It is needed only for WinRT types referenced by
  native interop interfaces. The windows-bindgen MIT and Apache license texts
  are preserved beside it.

Uncompressed SHA-256 hashes:

- `Windows.Win32.winmd`: `b9e476a81e14060040804e4cf09b2973fc53a174befc7b3b670d4db72eef55af`
- `Microsoft.Direct3D.D3D12.winmd`: `bca2f7053543c734ca5df9c4242c1508f5d1173fbe502f4fcc1f03e6de095176`
- `Windows.winmd`: `aea3e9828927aedd1ace2b927911e826f386d5c52dc6bd4151c10d314cb1adbf`
