# BltFast key-flag and clipper evidence

This probe was measured on Windows Server 2025 build 26100 by Kikizake's
unmodified MSVC runner. Both x86 and x64 completed and each captured 162 cases.
The 159 BltFast status/pixel pairs are identical on the two architectures.
The three remaining setup cases record descriptors and confirm the two source
pixels (one equals the installed key) and both pre-blit destination pixels.

* [Second Windows run](https://github.com/komodaru/kikizake/actions/runs/49760674610)
  at `3dfff35b9b82d46a6358d1610a567ed83399dda2`, against runner source from
  `b0992436721931af75001eeb3bfee66e411e4127`. Its first 54 cases replicate the
  [original Windows run](https://github.com/komodaru/kikizake/actions/runs/49750623278).
  The remaining cases isolate an unconfigured source key, a zero-width source
  rectangle, and an out-of-surface destination.
* Raw, unedited Windows stdout and original metadata: [x86 artifact](https://github.com/komodaru/kikizake/actions/runs/49760674610/artifacts/16981122289)
  (ZIP SHA-256 `eb2bddfb825f8bfdd89647fe5d0012fa54d34684481cfaa4905649459b7f7455`);
  [x64 artifact](https://github.com/komodaru/kikizake/actions/runs/49760674610/artifacts/16980726665)
  (ZIP SHA-256 `1af6a4e6523f02a55cbb8abf476ba0df3597345ccdd22035293fd41627d68699`).
  Both binaries exited 0 with empty stderr. File versions, executable/dll hashes,
  fixture identity and architecture are in the original metadata. The stored
  metadata and input use repository-standard LF; converting the input to CRLF
  reproduces the checkout bytes and its recorded SHA-256. The stdout files
  are byte-for-byte copies of the two artifacts.
* Model coverage: 8, RGB565 and RGB32 system-memory offscreen surfaces under
  DDSCL_NORMAL. Invalid rectangles precede key checks, which precede clipper
  rejection. Both key flags mean an unkeyed blit even without a source key.
  The test compares every status/pixel line; only descriptors in the three
  setup cases are diagnostic and outside this law.

To recapture in a Windows developer prompt, convert `cases.txt` to CRLF and copy it into the runner's
`cases/ddfastprobe.txt` in a scratch worktree. Use
`runner/msvc/build.py --mingw-headers <pinned bindings directory> --out out ddfastprobe`
as in the root README, then run `out/msvc_ddfastprobe-32.exe` or `-64.exe`.
Use the raw stdout and recorded input hash, not the model's output, as evidence.
