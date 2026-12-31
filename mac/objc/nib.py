# nib.py <path>: what a compiled nib holds, one fact a line. A nib is a file or a directory of files.
# For a keyed archive: its keys, and every object with its class, its keys and what each key holds.
import os
import plistlib
import struct
import sys


def shown(value, objects):
    if isinstance(value, plistlib.UID):
        target = objects[value.data]
        if isinstance(target, str):
            return f"#{value.data} {target!r}"
        return f"#{value.data}"
    if isinstance(value, list):
        return "[" + ", ".join(shown(item, objects) for item in value) + "]"
    if isinstance(value, bytes):
        return f"bytes {value[:64].hex()}" + (f" (+{len(value) - 64})" if len(value) > 64 else "")
    return repr(value)


def varint(data, at):
    # seven bits a byte, low first; the last byte has the high bit set
    value, shift = 0, 0
    while True:
        byte = data[at]
        value |= (byte & 0x7F) << shift
        shift += 7
        at += 1
        if byte & 0x80:
            return value, at


FIXED = {0: "<b", 1: "<h", 2: "<i", 3: "<q", 6: "<f", 7: "<d", 10: "<I"}


def archive(data):
    header = struct.unpack_from("<10I", data, 10)
    print("versions", header[0], header[1])
    (objects, at_objects), (keys, at_keys), (values, at_values), (classes, at_classes) = [
        header[i : i + 2] for i in range(2, 10, 2)
    ]
    names = []
    at = at_keys
    for _ in range(keys):
        length, at = varint(data, at)
        names.append(data[at : at + length].decode())
        at += length
    kinds = []
    at = at_classes
    for number in range(classes):
        length, at = varint(data, at)
        extras, at = varint(data, at)
        fallbacks = list(struct.unpack_from(f"<{extras}I", data, at))
        at += 4 * extras
        kinds.append(data[at : at + length].rstrip(b"\0").decode())
        print("class", number, kinds[-1], "fallbacks", fallbacks)
        at += length
    held = []
    at = at_values
    for _ in range(values):
        key, at = varint(data, at)
        kind = data[at]
        at += 1
        if kind in FIXED:
            form = FIXED[kind]
            value = struct.unpack_from(form, data, at)[0]
            at += struct.calcsize(form)
        elif kind == 8:
            length, at = varint(data, at)
            value = data[at : at + length]
            at += length
        else:
            value = {4: True, 5: False, 9: None}[kind]
        held.append((names[key], kind, value))
    at = at_objects
    for number in range(objects):
        kind, at = varint(data, at)
        first, at = varint(data, at)
        count, at = varint(data, at)
        print(number, kinds[kind])
        for name, form, value in held[first : first + count]:
            if form == 8:
                # (long data is what the system put there, such as a colour profile: only its start)
                value = f"bytes {value[:96].hex()}" + (f" (+{len(value) - 96})" if len(value) > 96 else "")
            print("   ", name, form, value)


def dump(path):
    with open(path, "rb") as handle:
        data = handle.read()
    print("magic", data[:10])
    if data.startswith(b"NIBArchive"):
        archive(data)
        return
    if not data.startswith(b"bplist00") and not data.startswith(b"<?xml"):
        return
    plist = plistlib.loads(data)
    print("keys", sorted(plist))
    print("archiver", plist.get("$archiver"), plist.get("$version"))
    objects = plist.get("$objects", [])
    for key, value in sorted(plist.get("$top", {}).items()):
        print("top", key, shown(value, objects))
    for number, item in enumerate(objects):
        if isinstance(item, dict) and "$classname" in item:
            print(number, "class", item["$classname"], item["$classes"])
        elif isinstance(item, dict):
            kind = objects[item["$class"].data]["$classname"] if "$class" in item else "dictionary"
            print(number, kind)
            for key in sorted(item):
                if key != "$class":
                    print("   ", key, "=", shown(item[key], objects))
        else:
            print(number, shown(item, objects))


path = sys.argv[1]
if os.path.isdir(path):
    for name in sorted(os.listdir(path)):
        print("file", name)
        dump(os.path.join(path, name))
else:
    print("file")
    dump(path)
