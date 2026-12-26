# Windows Vulkan loader fixture

The existing MSVC x86/x64 matrix runs `vulkan_loader.c` on Windows-2025, only with
the system-installed `vulkan-1.dll`. It does not install a runtime, layer or driver,
launch a third-party app, require a GPU or change the recorded-suite fingerprint.
The artifacts `windows-vulkan-loader-32` and `windows-vulkan-loader-64` contain the
validated stdout, exact tested commit and SHA-256 of the probe and validator.

An `observed` line is emitted only **after** a Vulkan call returns. The initial
`GetProcAddress` is just loader availability, while invoking the returned
`vkGetInstanceProcAddr` is an actual Vulkan call even when the lookup returns null.
A missing DLL or resolver does not count as a Vulkan observation. Extension
enumeration records Vulkan's exact result and a bounded count or list. The line
`advertised VK_KHR_win32_surface` is only a capability description, never evidence
of a Windows surface creation call. This fixture makes no instance or surface;
driver/context comparisons and Win32 WSI calls are separate follow-ups. A process
timeout or incomplete transcript fails instead of becoming a skipped observation.

The probe's minimal bootstrap ABI is checked against Khronos headers pinned at
[b32b336a](https://github.com/KhronosGroup/Vulkan-Headers/tree/b32b336a4e540ca06c830c48deee337b6f5bca20/include/vulkan)
(`vk_platform.h`, `vulkan_core.h`). See Khronos for the
[global resolver](https://docs.vulkan.org/refpages/latest/refpages/source/vkGetInstanceProcAddr.html)
and [the optional Win32 surface extension](https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_win32_surface.html).
Run `python -B tests/vulkan_loader.py` for the offline evidence-parser checks.
