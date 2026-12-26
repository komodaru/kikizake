"""One line per test of a CTest JUnit report, by name: `run` (passed), `fail` or `notrun`.
results.py <results.xml>"""
import sys
import xml.etree.ElementTree as ElementTree


def lines(report):
    tests = sorted((case.get("name"), case.get("status")) for case in report.iter("testcase"))
    if not tests:
        raise SystemExit("no test in the report")
    return [f"{status} {name}" for name, status in tests]


if __name__ == "__main__":
    print("\n".join(lines(ElementTree.parse(sys.argv[1]).getroot())))
