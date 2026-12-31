#!/usr/bin/env python3
"""keyed.py <nib>: what a nib compiled for an older macOS holds, as text.

Such a nib is a binary property list made by NSKeyedArchiver, or a directory with one in
keyedobjects.nib. One object of its `$objects` a line, by number, and a UID as `@number`. Long data is cut
to its first bytes and its length, so that no profile of Apple's is kept."""

import os
import plistlib
import sys

KEPT = 96


def shown(value):
    if isinstance(value, plistlib.UID):
        return f"@{value.data}"
    if isinstance(value, bytes):
        return f"data[{len(value)}] {value[:KEPT].hex()}"
    if isinstance(value, dict):
        return "{" + ", ".join(f"{key!r}: {shown(value[key])}" for key in sorted(value)) + "}"
    if isinstance(value, list):
        return "[" + ", ".join(shown(item) for item in value) + "]"
    return repr(value)


def main(path):
    if os.path.isdir(path):
        path = os.path.join(path, "keyedobjects.nib")
    with open(path, "rb") as file:
        head = file.read(8)
        file.seek(0)
        if head.startswith(b"NIBArchive"[:8]):
            print("NIBArchive")
            return
        held = plistlib.load(file)
    print(f"archiver {held.get('$archiver')} version {held.get('$version')}")
    print(f"top {shown(held.get('$top'))}")
    for number, value in enumerate(held.get("$objects", [])):
        print(f"{number} {shown(value)}")


if __name__ == "__main__":
    main(sys.argv[1])
