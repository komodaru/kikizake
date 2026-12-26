"""Kernel object observations with empty names on Windows x86."""

from hashlib import sha256


SOURCE = "4bd8e9f72a9776c5aa2f4d76a705b788ff6e0d7e51d80c0635682aebc7f44c91"
_TEXT = "e09ab0d8219c54b8bede8e8b822ff07c349afe2a70dada19e30c2411fcee834b"
_RECORD = "f6994d097845f275547053820c0f067e5c2404b92aa81ec0c0811f8d8a291c70"

# Each output line records one API. For two simultaneous results the first
# call anchors the pair. Thread completion records the wait, not CreateThread.
_SITES = (
    (27, "CreateEventA"),
    (30, "CreateEventA"),
    (32, "SetEvent"),
    (33, "WaitForSingleObject"),
    (34, "WaitForSingleObject"),
    (36, "CreateEventW"),
    (38, "WaitForSingleObject"),
    (39, "WaitForSingleObject"),
    (40, "OpenEventA"),
    (41, "OpenEventW"),
    (51, "WaitForSingleObject"),
    (57, "WaitForSingleObject"),
    (63, "CreateMutexA"),
    (66, "CreateMutexA"),
    (68, "OpenMutexA"),
    (71, "CreateSemaphoreA"),
    (74, "WaitForSingleObject"),
    (75, "WaitForSingleObject"),
    (78, "CreateWaitableTimerA"),
    (82, "SetWaitableTimer"),
    (83, "WaitForSingleObject"),
    (84, "WaitForSingleObject"),
    (87, "CreateFileMappingA"),
    (90, "CreateFileMappingA"),
    (92, "MapViewOfFile"),
    (97, "OpenFileMappingA"),
)


def bind(source, output):
    if sha256(source.replace("\r\n", "\n").encode()).hexdigest() != _TEXT:
        raise ValueError("unreviewed emptyname source")
    if [n for n, _ in output] != list(range(1, 27)):
        raise ValueError("incomplete emptyname recording")
    if sha256("\n".join(t for _, t in output).encode()).hexdigest() != _RECORD:
        raise ValueError("changed emptyname observations")
    lines = source.splitlines()
    rows = []
    for (site, name), (ln, text) in zip(_SITES, output, strict=True):
        if name + "(" not in lines[site - 1]:
            raise ValueError(f"unexpected emptyname call at {site}")
        rows.append((name, site, ln, text))
    return rows
