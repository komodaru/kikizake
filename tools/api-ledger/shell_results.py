"""Path strings from the fixed input arrays of shell-32."""

from hashlib import sha256


SOURCE = "2863534a31c4877a6d92d58b119ffdd7f425f5d1e80eee17fe56dc1731401f9e"
_TEXT = "7893c8b5b3a1cdee49e7b3ec64f2d67c332d2f7f82ba80c86532a787ae65c3fe"
_PATHS = "21acef6af8194427682b8c8341022c2528819bb53111ca54c329bf241f39b7a6"


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed shell source")
    if [n for n, _ in output] != list(range(1, 152)):
        raise ValueError("incomplete shell recording")
    if sha256("\n".join(t for _, t in output[:124]).encode()).hexdigest() != _PATHS:
        raise ValueError("changed shell paths")
    lines = source.splitlines()
    rows = []

    def observe(api, site, ln, label):
        text = output[ln - 1][1]
        if api + "(" not in lines[site - 1] or not text.lstrip().startswith(label):
            raise ValueError(f"unexpected path observation at {ln}")
        rows.append((api, site, ln, text))

    for start in range(1, 97, 6):
        observe("PathFindFileNameA", 21, start + 1, "name ")
        observe("PathFindExtensionA", 21, start + 1, "name ")
        observe("PathIsRelativeA", 22, start + 1, "name ")
        observe("PathRemoveFileSpecA", 23, start + 2, "removespec ")
        observe("PathStripPathA", 24, start + 3, "strip ")
        observe("PathAddBackslashA", 25, start + 4, "addbs ")
        observe("PathRemoveBackslashA", 26, start + 5, "rmbs ")
    for ln in range(97, 117, 2):
        observe("PathCombineA", 32, ln, "combine ")
        # The conditional expression prints a literal zero for a null suffix.
        if " + (null) -> " not in output[ln - 1][1]:
            observe("PathAppendA", 35, ln + 1, "append ")
    for ln in range(117, 125):
        observe("PathCanonicalizeA", 41, ln, "canon ")
    return rows
