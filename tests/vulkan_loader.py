"""Check the native Vulkan loader transcript, without requiring a driver."""

import argparse
import re
from pathlib import Path
import unittest

MAX_EXTENSIONS = 256


def validate(text, arch):
    rows = text.splitlines()
    if not rows or rows[0] != f"kikizake vulkan-loader {arch}" or rows[-1] != "done":
        raise ValueError("missing architecture header or terminal marker")
    rows = iter(rows[1:-1])
    measured = set()

    def take(pattern):
        row = next(rows, "")
        m = re.fullmatch(pattern, row)
        if not m:
            raise ValueError(f"unexpected probe result: {row!r}")
        return m.groups()

    first, = take(r"(unavailable loader [0-9]+|unavailable resolver|observed vkGetInstanceProcAddr [01])")
    if first.startswith("observed"):
        measured.add("vkGetInstanceProcAddr")
        if first.endswith("0"):
            take(r"unavailable enumerator")
        else:
            api = "vkEnumerateInstanceExtensionProperties"
            status, count = map(int, take(rf"observed {api} count (-?[0-9]+) ([0-9]+)"))
            measured.add(api)
            if status == 0 and count <= MAX_EXTENSIONS:
                status, listed = map(int, take(rf"observed {api} list (-?[0-9]+) ([0-9]+)"))
                if status == 0 and listed <= count:
                    take(r"advertised VK_KHR_win32_surface [01]")
                else:
                    take(r"unavailable extension-list")
            else:
                take(r"unavailable extension-list")
    if next(rows, None) is not None:
        raise ValueError("unexpected rows after the final probe result")
    return measured


class Probe(unittest.TestCase):
    def test_unavailable_is_not_measurement(self):
        for reason in ("unavailable loader 126", "unavailable resolver"):
            self.assertEqual(validate(f"kikizake vulkan-loader 32\n{reason}\ndone\n", "32"), set())
        self.assertEqual(
            validate("kikizake vulkan-loader 64\nobserved vkGetInstanceProcAddr 0\nunavailable enumerator\ndone\n", "64"),
            {"vkGetInstanceProcAddr"},
        )

    def test_real_calls_and_optional_wsi_advertisement_are_separate(self):
        text = (
            "kikizake vulkan-loader 64\nobserved vkGetInstanceProcAddr 1\n"
            "observed vkEnumerateInstanceExtensionProperties count 0 2\n"
            "observed vkEnumerateInstanceExtensionProperties list 0 2\n"
            "advertised VK_KHR_win32_surface 1\ndone\n"
        )
        self.assertEqual(validate(text.replace("\n", "\r\n"), "64"), {
            "vkGetInstanceProcAddr", "vkEnumerateInstanceExtensionProperties",
        })
        for bad in (text.replace(" 64", " 32"), text.replace("done\n", ""), text.replace(" list 0 2", " list 5 2")):
            with self.assertRaises(ValueError):
                validate(bad, "64")

    def test_report_errors_and_bounds_without_faking_wsi(self):
        prefix = "kikizake vulkan-loader 64\nobserved vkGetInstanceProcAddr 1\n"
        api = "observed vkEnumerateInstanceExtensionProperties"
        for steps in (f"{api} count -3 0\n", f"{api} count 0 257\n", f"{api} count 0 2\n{api} list 5 1\n"):
            present = validate(prefix + steps + "unavailable extension-list\ndone\n", "64")
            self.assertEqual(present, {"vkGetInstanceProcAddr", "vkEnumerateInstanceExtensionProperties"})


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", type=Path, help="verify a captured native transcript")
    parser.add_argument("--arch", choices=("32", "64"))
    args = parser.parse_args()
    if args.check:
        if args.arch is None:
            parser.error("--check requires --arch")
        text = args.check.read_text(encoding="ascii")
        validate(text, args.arch)
        print(text, end="")
    elif args.arch is None:
        unittest.main(argv=[__file__])
    else:
        parser.error("--arch requires --check")
