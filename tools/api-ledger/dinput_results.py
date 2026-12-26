"""Match the x86 DirectInput A/W device-info replies to the correct interface."""

from hashlib import sha256


SOURCE = "3ea826f71cda29015313e17d410f8922d9f004ba22c6ce902b1d75d446068186"
C_TEXT = "848401a436d5e64f18421cf12536a2b6ae66fb3c3502af2a0b609b9a30784f0e"
OUTPUT = "153f0231b0a8b7198d7712f2110f079cee3b41d86c510229eac873f03009bf00"


def bind(source, output):
    if sha256(source.encode()).hexdigest() != C_TEXT:
        raise ValueError("unreviewed DirectInput source")
    text = "".join(s + "\n" for _, s in output)
    if [n for n, _ in output] != list(range(1, 49)) or sha256(text.encode()).hexdigest() != OUTPUT:
        raise ValueError("unexpected DirectInput device-info transcript")
    rows = []

    def take(n, prefix, line, api):
        reply = output[n - 1][1]
        if not reply.startswith(prefix + " "):
            raise ValueError(f"wrong DirectInput receiver at {n}")
        rows.append((api, line, n, reply))

    take(1, "DirectInput8Create A", 49, "DirectInput8Create")
    take(28, "DirectInput8Create W", 66, "DirectInput8Create")
    for start, label, variant in ((2, "keyboard8", "A"), (14, "mouse8", "A"), (29, "keyboard8W", "W")):
        wide = variant == "W"
        take(start, label + " CreateDevice", 70 if wide else 56, f"IDirectInput8{variant}_CreateDevice")
        for n in range(start + 1, start + 11):
            take(n, label + " GetDeviceInfo", 25 if wide else 26, f"IDirectInputDevice8{variant}_GetDeviceInfo")
    # Only the callback fields are observed, not the HRESULT of EnumDevices.
    for n in (26, 27):
        take(n, "A8 enum:", 62, "IDirectInput8A_EnumDevices")
    for n in (40, 41):
        take(n, "W8 enum:", 76, "IDirectInput8W_EnumDevices")
    take(42, "dinput.dll DirectInputCreateA", 82, "GetProcAddress")
    take(44, "keyboard3 CreateDevice", 90, "IDirectInputA_CreateDevice")
    for n in range(45, 48):
        take(n, "keyboard3 GetDeviceInfo", 98, "IDirectInputDeviceA_GetDeviceInfo")
    return sorted(rows, key=lambda row: row[2])
