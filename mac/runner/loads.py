"""Asks macOS to execute the files of the suite `loads` and prints what became of each:
`run errno <n>` (execve refused it), `run exit <status> <output>` or `run signal <n> <output>`.
loads.py <case file>

The program in a file writes what it finds in memory; its output is printed in hexadecimal.
"""
import os
import select
import signal
import sys
import time

DIRECTORY = "/private/tmp/kikizake-loads"


def drained(output, child, patience=20):
    """All that comes through `output` until its end, or None when that takes longer than
    `patience` seconds; `child` is then sent SIGKILL."""
    shown, deadline = bytearray(), time.monotonic() + patience
    with os.fdopen(output, "rb", buffering=0) as pipe:
        while True:
            left = deadline - time.monotonic()
            if left <= 0 or not select.select([pipe], [], [], left)[0]:
                os.kill(child, signal.SIGKILL)
                return None
            piece = pipe.read(65536)
            if not piece:
                return bytes(shown)
            shown += piece


def execute(path, given):
    """The outcome of execve(path) in a new process, with nothing in its environment. `given`,
    when not None, is all that its standard input, a pipe, holds."""
    if given is not None:
        reads, fills = os.pipe()
        os.set_blocking(fills, False)
        # (all of it is there before the program starts, or the case is not the one described)
        if given and os.write(fills, given) != len(given):
            raise SystemExit("the input does not fit into a pipe")
        os.close(fills)
    output, writes = os.pipe()
    refused, refuses = os.pipe()  # (closed by a successful execve)
    child = os.fork()
    if child == 0:
        os.dup2(writes, 1)
        if given is not None:
            os.dup2(reads, 0)
        signal.alarm(10)
        try:
            os.execve(path, [path], {})
        except OSError as error:
            os.write(refuses, b"%d" % error.errno)
        os._exit(0)
    os.close(writes)
    os.close(refuses)
    if given is not None:
        os.close(reads)
    shown = drained(output, child)
    if shown is None:
        # (SIGALRM did not end it: the kernel holds the process, so nobody waits for it)
        return "hang"
    with os.fdopen(refused, "rb") as pipe:
        errno = pipe.read()
    _, status = os.waitpid(child, 0)
    if errno:
        return "errno " + errno.decode()
    kind = f"signal {os.WTERMSIG(status)}" if os.WIFSIGNALED(status) else f"exit {os.WEXITSTATUS(status)}"
    return f"{kind} {shown.hex()}".rstrip()


def main():
    os.makedirs(DIRECTORY, exist_ok=True)
    content, count, given = bytearray(), 0, None
    with open(sys.argv[1]) as cases:
        for line in cases:
            match line.split():
                case ["case", _]:
                    given = None
                    print(line, end="")
                case ["end"]:
                    print(line, end="")
                case ["input", times]:
                    given = b""
                case ["input", times, data]:
                    given = bytes.fromhex(data) * int(times)
                case ["file", size]:
                    content = bytearray(int(size))
                case ["at", at, data]:
                    data = bytes.fromhex(data)
                    content[int(at) : int(at) + len(data)] = data
                case ["run"]:
                    # (a name of its own: the kernel remembers what it saw in a file)
                    path = f"{DIRECTORY}/{count}"
                    count += 1
                    with open(path, "wb") as file:
                        file.write(content)
                    os.chmod(path, 0o755)
                    print("run", execute(path, given), flush=True)
                    os.unlink(path)
                case [] | ["#", *_]:
                    pass
                case words:
                    raise SystemExit(f"not a line: {words}")
    os.rmdir(DIRECTORY)
    print("done")


if __name__ == "__main__":
    main()
