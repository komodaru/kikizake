"""Asks macOS to execute the files of the suite `loads` and prints what became of each:
`run errno <n>` (execve refused it), `run exit <status> <output>` or `run signal <n> <output>`.
loads.py <case file>

The program in a file writes what it finds in memory; its output is printed in hexadecimal.
"""
import os
import signal
import sys

DIRECTORY = "/private/tmp/kikizake-loads"


def execute(path):
    """The outcome of execve(path) in a new process, with nothing in its environment."""
    output, writes = os.pipe()
    refused, refuses = os.pipe()  # (closed by a successful execve)
    child = os.fork()
    if child == 0:
        os.dup2(writes, 1)
        signal.alarm(10)
        try:
            os.execve(path, [path], {})
        except OSError as error:
            os.write(refuses, b"%d" % error.errno)
        os._exit(0)
    os.close(writes)
    os.close(refuses)
    with os.fdopen(output, "rb") as pipe:
        shown = pipe.read()
    with os.fdopen(refused, "rb") as pipe:
        errno = pipe.read()
    _, status = os.waitpid(child, 0)
    if errno:
        return "errno " + errno.decode()
    kind = f"signal {os.WTERMSIG(status)}" if os.WIFSIGNALED(status) else f"exit {os.WEXITSTATUS(status)}"
    return f"{kind} {shown.hex()}".rstrip()


def main():
    os.makedirs(DIRECTORY, exist_ok=True)
    content, count = bytearray(), 0
    with open(sys.argv[1]) as cases:
        for line in cases:
            match line.split():
                case ["case", _] | ["end"]:
                    print(line, end="")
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
                    print("run", execute(path), flush=True)
                    os.unlink(path)
                case [] | ["#", *_]:
                    pass
                case words:
                    raise SystemExit(f"not a line: {words}")
    os.rmdir(DIRECTORY)
    print("done")


if __name__ == "__main__":
    main()
