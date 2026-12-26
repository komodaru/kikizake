"""Configuration Manager observations on Windows x86."""

from hashlib import sha256


SOURCE = "ab6088d4e7abd88d50b5b796a18b374adfbfafadb666e0da7331bb79c5216c64"
_TEXT = "92369758ae45714f28ddb114888830f964bcbc7f9c4b230c08f4415755a98acf"
_RECORD = "735299a6393df2cae4262931bf74719b5fdff189812e4b967ad92ab6491279aa"

# Explicit call results only. Export lookup, HID enumeration, the filter
# structure size and the separate user32 notification tests are excluded.
_SITES = (
    (12, 46, "CM_Get_Device_Interface_List_SizeW"),
    (13, 47, "CM_Get_Device_Interface_List_SizeW"),
    *((ln, 48, "CM_Get_Device_Interface_List_SizeW") for ln in range(14, 18)),
    (18, 49, "CM_Get_Device_Interface_List_SizeW"),
    (19, 50, "CM_Get_Device_Interface_List_SizeW"),
    (20, 51, "CM_Get_Device_Interface_List_SizeA"),
    (22, 55, "CM_Get_Device_Interface_ListW"),
    (23, 56, "CM_Get_Device_Interface_ListW"),
    (24, 57, "CM_Get_Device_Interface_ListW"),
    (25, 58, "CM_Get_Device_Interface_ListW"),
    (26, 60, "CM_Get_Device_Interface_ListW"),
    (27, 65, "CM_Get_Device_Interface_ListA"),
    (28, 69, "CM_Get_Device_Interface_ListW"),
    (30, 79, "CM_Locate_DevNodeW"),
    (31, 80, "CM_Locate_DevNodeW"),
    (32, 82, "CM_Locate_DevNodeW"),
    (33, 83, "CM_Locate_DevNodeW"),
    (34, 84, "CM_Locate_DevNodeW"),
    (35, 85, "CM_Locate_DevNodeW"),
    (36, 86, "CM_Get_Parent"),
    (37, 87, "CM_Get_Parent"),
    (38, 92, "CM_Get_Device_Interface_PropertyW"),
    (39, 93, "CM_Get_Device_Interface_PropertyW"),
    *((ln, 96, "CM_MapCrToWin32Err") for ln in range(40, 65)),
    (66, 104, "CM_Register_Notification"),
    (67, 105, "CM_Register_Notification"),
    (68, 106, "CM_Register_Notification"),
    (69, 107, "CM_Register_Notification"),
    (70, 109, "CM_Unregister_Notification"),
    (71, 110, "CM_Unregister_Notification"),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed cfgmgr source")
    if [n for n, _ in output] != list(range(1, 78)):
        raise ValueError("incomplete cfgmgr recording")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _RECORD:
        raise ValueError("changed cfgmgr observations")
    lines = source.splitlines()
    rows = []
    for ln, site, name in _SITES:
        text = output[ln - 1][1]
        if name + "(" not in lines[site - 1]:
            raise ValueError(f"unexpected cfgmgr call at {site}")
        rows.append((name, site, ln, text))
    return rows
