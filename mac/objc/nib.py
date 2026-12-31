# nib.py <path>: what a compiled nib holds, one fact a line. A nib is a file or a directory of files.
# For a keyed archive: its keys, and every object with its class, its keys and what each key holds.
import os
import plistlib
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


def dump(path):
    with open(path, "rb") as handle:
        data = handle.read()
    print("magic", data[:8])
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
