//! A case file through the model: the words of its lines, and the executor's output (README.md).
use crate::load::{self, End, Refusal};
use crate::model::{Answer, List, Placed, START, Seen, Stat, System, Time, Times};

/// A line no executor can run: its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadLine(pub usize);

/// A number as the case files write it: decimal, 0x hexadecimal or 0 octal, with a sign.
fn number(word: &str) -> Option<i64> {
    let (minus, digits) = word.strip_prefix('-').map_or((false, word), |d| (true, d));
    let (digits, base) = match (digits.strip_prefix("0x"), digits.strip_prefix('0')) {
        (Some(hex), _) => (hex, 16),
        (None, Some(octal)) if !octal.is_empty() => (octal, 8),
        (None, _) => (digits, 10),
    };
    if digits.starts_with(['+', '-']) {
        return None;
    }
    let value = i64::from_str_radix(digits, base).ok()?;
    if minus { value.checked_neg() } else { Some(value) }
}

/// The empty word is written ''.
fn text(word: &str) -> &str {
    if word == "''" { "" } else { word }
}

fn counted(bytes: &[u8]) -> String {
    let mut shown = format!("{} ", bytes.len());
    for b in bytes {
        shown.push_str(&format!("{b:02x}"));
    }
    shown
}
fn stat(s: Stat) -> String {
    format!("0 mode 0{:o} links {} size {}", s.mode, s.links, s.size)
}
fn space(s: Stat) -> String {
    format!("0 size {} blocks {} of 4096 flags 0", s.size, s.blocks)
}
fn done(_: ()) -> String {
    "0".to_owned()
}
/// A time as the number of the moment it is in, or itself when only a case can have set it.
fn time(t: Time, clock: Time) -> String {
    let (seconds, nanoseconds) = t.parts();
    if seconds < 978_307_200 || t > clock {
        format!("={seconds}.{nanoseconds}")
    } else if t < START {
        "old".to_owned()
    } else {
        seconds.saturating_sub(START.parts().0).to_string()
    }
}
fn times(t: Times, clock: Time) -> String {
    let [a, m, c, b] = [t.accessed, t.modified, t.changed, t.created].map(|t| time(t, clock));
    format!("0 a {a} m {m} c {c} b {b}")
}
fn list(s: &mut System, fd: i64, l: List) -> String {
    let mut shown = format!("{} at {}", l.entries.iter().fold(0_usize, |n, e| n.saturating_add(e.length)), l.position);
    let known = if s.look_through(fd, &l).is_ok() { "same" } else { "gone" };
    for e in l.entries {
        shown.push_str(&format!(" [{} 0 {} {} {known}]", e.length, e.kind, e.name));
    }
    if let Some(end) = l.end {
        shown.push_str(&format!(" flags {}", u8::from(end)));
    }
    shown
}
fn placed(p: Placed) -> String {
    match p {
        // (what is far from the region is not told)
        Placed::At(at) if (-0x4_0000..0x4_0000).contains(&at) => at.to_string(),
        Placed::At(_) => "elsewhere".to_owned(),
        Placed::Nowhere => "null".to_owned(),
    }
}
fn pages(seen: &[Seen]) -> String {
    let one = |s: &Seen| match s {
        Seen::Nothing => "-".to_owned(),
        Seen::Read(byte) => format!("r{byte}"),
        Seen::Written(byte) => format!("w{byte}"),
    };
    seen.iter().map(one).collect::<Vec<_>>().join(" ")
}

/// What one call answers, as the executor prints it after the call's name; None for a line that
/// is not one of the executor's calls.
pub fn call(system: &mut System, words: &[&str]) -> Option<Answer<String>> {
    let n = |w: &str| number(w);
    let count = |w: &str| usize::try_from(number(w)?).ok().filter(|&n| n <= 4096);
    let mode = |w: &str| u16::try_from(number(w)?).ok();
    let s = system;
    Some(match *words {
        ["read", fd, c] => s.read(n(fd)?, count(c)?).map(|b| counted(&b)),
        ["write", fd, b] => s.write(n(fd)?, text(b).as_bytes()).map(|n| n.to_string()),
        ["open", p, f, m] => s.open(text(p), u32::try_from(n(f)?).ok()?, mode(m)?).map(|n| n.to_string()),
        ["close", fd] => s.close(n(fd)?).map(done),
        ["link", a, b] => s.link(text(a), text(b)).map(done),
        ["unlink", p] => s.unlink(text(p)).map(done),
        ["chdir", p] => s.chdir(text(p)).map(done),
        ["chmod", p, m] => s.chmod(text(p), mode(m)?).map(done),
        ["access", p, w] => s.access(text(p), n(w)?).map(done),
        ["dup", fd] => s.dup(n(fd)?, 0, false).map(|n| n.to_string()),
        ["pipe"] => s.pipe().map(|(read, write)| format!("{read} {write}")),
        ["symlink", to, p] => s.symlink(text(to), text(p)).map(done),
        ["readlink", p, c] => s.readlink(text(p), count(c)?).map(|b| counted(&b)),
        ["umask", m] => Ok(s.umask(mode(m)?).to_string()),
        ["dup2", fd, to] => s.dup2(n(fd)?, n(to)?).map(|n| n.to_string()),
        ["fcntl", fd, c, v] => s.fcntl(n(fd)?, n(c)?, n(v)?).map(|n| n.to_string()),
        ["rename", a, b] => s.rename(text(a), text(b)).map(done),
        ["mkdir", p, m] => s.mkdir(text(p), mode(m)?).map(done),
        ["rmdir", p] => s.rmdir(text(p)).map(done),
        ["isatty", fd] => s.isatty(n(fd)?).map(done),
        ["take", fd, at, c] => s.take(n(fd)?, n(at)?, count(c)?).map(|n| n.to_string()),
        ["pread", fd, c, o] => s.pread(n(fd)?, count(c)?, n(o)?).map(|b| counted(&b)),
        ["pwrite", fd, b, o] => s.pwrite(n(fd)?, text(b).as_bytes(), n(o)?).map(|n| n.to_string()),
        ["lseek", fd, o, w] => s.lseek(n(fd)?, n(o)?, n(w)?).map(|n| n.to_string()),
        ["truncate", p, z] => s.truncate(text(p), n(z)?).map(done),
        ["ftruncate", fd, z] => s.ftruncate(n(fd)?, n(z)?).map(done),
        ["stat", p] => s.stat(text(p), true).map(stat),
        ["lstat", p] => s.stat(text(p), false).map(stat),
        ["fstat", fd] => s.fstat(n(fd)?).map(stat),
        ["space", p] => s.stat(text(p), false).map(space),
        ["times", p] => s.times(text(p)).map(|t| times(t, s.clock())),
        ["ftimes", fd] => s.ftimes(n(fd)?).map(|t| times(t, s.clock())),
        ["touch", p] => s.utimes(text(p), None).map(done),
        ["utimes", p, a, am, m, mm] => s.utimes(text(p), Some([n(a)?, n(am)?, n(m)?, n(mm)?])).map(done),
        ["futimes", fd, a, am, m, mm] => s.futimes(n(fd)?, [n(a)?, n(am)?, n(m)?, n(mm)?]).map(done),
        ["fsync", fd] => s.fsync(n(fd)?).map(done),
        ["list", fd, c] => {
            let fd = n(fd)?;
            s.list(fd, count(c)?).map(|l| list(s, fd, l))
        }
        ["mmap", at, size, protection, flags, fd, offset] => s.mmap(n(at)?, n(size)?, n(protection)?, n(flags)?, n(fd)?, n(offset)?).map(placed),
        ["munmap", at, size] => s.munmap(n(at)?, n(size)?).map(done),
        ["mprotect", at, size, protection] => s.mprotect(n(at)?, n(size)?, n(protection)?).map(done),
        ["msync", at, size, flags] => s.msync(n(at)?, n(size)?, n(flags)?).map(done),
        ["fill", fd, at, c, offset] => {
            let (fd, at, count) = (n(fd)?, n(at)?, count(c)?);
            if s.is_copy_of_itself(fd, at, count) {
                return None;
            }
            s.pread_to(fd, at, count, n(offset)?).map(|n| n.to_string())
        }
        ["spill", fd, at, c, offset] => {
            let (fd, at, count) = (n(fd)?, n(at)?, count(c)?);
            if s.is_copy_of_itself(fd, at, count) {
                return None;
            }
            s.pwrite_from(fd, at, count, n(offset)?).map(|n| n.to_string())
        }
        ["pages"] => Ok(pages(&s.pages(16))),
        ["who"] => Ok(s.who().map(|held| if held { "1" } else { "0" }).join(" ")),
        _ => return None,
    })
}

/// A line of the suite `loads` that puts bytes in the file: `file <size>` or `at <where> <bytes>`.
fn fill(file: &mut Vec<u8>, words: &[&str]) -> Option<()> {
    match *words {
        ["file", size] => *file = vec![0; usize::try_from(number(size)?).ok().filter(|&n| n <= 0x10_0000)?],
        ["at", at, hex] => {
            let at = usize::try_from(number(at)?).ok()?;
            let bytes: Option<Vec<u8>> = hex.as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).collect();
            let bytes = bytes?;
            file.get_mut(at..at.checked_add(bytes.len())?)?.copy_from_slice(&bytes);
        }
        _ => return None,
    }
    Some(())
}

/// What runner/loads.py prints for execve of a file; None when its program is none of macho.rs'.
pub fn execute(file: &[u8]) -> Option<String> {
    if let Some(answer) = crate::dynamic::answer(file) {
        return Some(answer);
    }
    // (a program that can be anywhere is seen at one of the many places)
    let image = match load::load(file, 0x0123_4000) {
        Ok(image) => image,
        Err(Refusal::NotExecutable) => return Some("errno 8".to_owned()),
        Err(Refusal::OtherProcessor) => return Some("errno 86".to_owned()),
        Err(Refusal::BadTable) => return Some("errno 88".to_owned()),
        Err(Refusal::Killed) => return Some("signal 9".to_owned()),
    };
    let (shown, end) = load::run(file, &image).ok()?;
    let mut line = match end {
        End::Exit(status) => format!("exit {status}"),
        End::Signal(number) => format!("signal {number}"),
    };
    if !shown.is_empty() {
        line.push(' ');
        shown.iter().for_each(|b| line.push_str(&format!("{b:02x}")));
    }
    Some(line)
}

/// What macOS prints for a case file.
pub fn suite(cases: &str) -> Result<String, BadLine> {
    let mut out = String::new();
    let (mut system, mut file) = (System::new(), Vec::new());
    for (at, line) in (1..).zip(cases.lines()) {
        let words: Vec<&str> = line.split_ascii_whitespace().collect();
        match words.as_slice() {
            [] => {}
            [first, ..] if first.starts_with('#') => {}
            ["case", name] => {
                system = System::new();
                file.clear();
                out.push_str(&format!("case {name}\n"));
            }
            ["end"] => out.push_str("end\n"),
            ["feed", part] => system.feed(part.as_bytes()),
            ["piped"] => system.piped(),
            // (the model finds a dynamic file's input in the file itself)
            ["input", ..] => {}
            // (a case looks at what it read before the moment ends, README.md)
            ["tick"] if system.is_unsettled() => return Err(BadLine(at)),
            ["tick"] => {
                system.tick();
                out.push_str("tick\n");
            }
            ["file" | "at", ..] => fill(&mut file, &words).ok_or(BadLine(at))?,
            ["run"] => out.push_str(&format!("run {}\n", execute(&file).ok_or(BadLine(at))?)),
            [name, ..] => match call(&mut system, &words).ok_or(BadLine(at))? {
                Ok(answer) => out.push_str(&format!("{name} {answer}\n")),
                Err(error) => out.push_str(&format!("{name} errno {}\n", error.number())),
            },
        }
    }
    out.push_str("done\n");
    Ok(out)
}
