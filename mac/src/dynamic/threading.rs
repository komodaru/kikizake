//! The cases of pthread_create and pthread_join: the code of their `main`, and what macOS
//! prints for it.

use super::{Code, Function};

/// What a case of threads does.
#[derive(Clone, Copy, Debug)]
pub(super) enum Threading {
    /// a thread returns twice its argument: print what create and join give, and the value
    Value,
    /// join with no place for the value, then join the same thread again
    Twice,
    /// join of a pthread_t that no create made
    Junk(u32),
    /// errno of a thread and of main, each after a call that fails
    Errno,
    /// a key with a destructor: the values of the thread and of main
    Keys,
    /// a destructor that sets the value of its key again
    Again,
    /// the destructors of two keys, set in the order second, first
    Order,
    /// a thread calls exit(7) while main joins it
    Exit,
    /// four threads, joined from the last made
    Many,
    /// a thread creates a thread and joins it
    Nested,
    /// a thread joins itself
    Own,
    /// a thread is joined by another thread and then by main, while it still runs
    Both,
    /// a thread tries a mutex of this type that main holds, unlocks it, and then waits for it
    Mutex(u8),
    /// main waits for a semaphore that another thread signals a while later
    Semaphore,
    /// a thread writes this far below its stack pointer
    Deep(u32),
}

/// lea of the register (0x15 rdx, 0x35 rsi), [the code at `target`]
pub(super) fn address(code: &mut Code, register: u8, target: usize) {
    code.put(&[0x48, 0x8D, register]);
    let after = code.0.len().saturating_add(4);
    let distance = i64::try_from(target).unwrap_or(0).saturating_sub(i64::try_from(after).unwrap_or(0));
    let [a, b, c, d, ..] = distance.to_le_bytes();
    code.put(&[a, b, c, d]);
}

/// A function put among the code of `main`, which jumps over it. Where it starts is returned.
pub(super) fn routine(code: &mut Code, build: impl FnOnce(&mut Code)) -> usize {
    let mut body = Code(Vec::new());
    // (the place where the body will be, so that its slots are right)
    let start = code.0.len().saturating_add(5);
    body.0.resize(start, 0);
    build(&mut body);
    let body = body.0.split_off(start);
    code.put(&[0xE9]); // jmp past the function
    code.put(&u32::try_from(body.len()).unwrap_or(u32::MAX).to_le_bytes());
    code.put(&body);
    start
}

/// pthread_create(rsp + at, NULL, routine, rcx as `argument` leaves it). The answer is kept at
/// [rsp+56]: nothing is printed until a join, so that what the threads print has one place.
pub(super) fn create(code: &mut Code, at: u8, start: usize, argument: &[u8]) {
    code.put(argument);
    code.put(&[0x48, 0x8D, 0x7C, 0x24, at, 0x31, 0xF6]); // lea rdi, [rsp+at]; xor esi, esi
    address(code, 0x15, start);
    code.call(Function::PthreadCreate);
    code.put(&[0x09, 0x44, 0x24, 0x38]); // or [rsp+56], eax
}

/// after a join: print what the creates answered, then the join
fn answered(code: &mut Code) {
    code.put(&[0x89, 0x44, 0x24, 0x30, 0x8B, 0x74, 0x24, 0x38]); // mov [rsp+48], eax; mov esi, [rsp+56]
    code.show(b"%d;");
    code.put(&[0x8B, 0x74, 0x24, 0x30]); // mov esi, [rsp+48]
    code.show(b"%d;");
}

/// pthread_join([rsp + at], rsp + 8), and print the value too
pub(super) fn join(code: &mut Code, at: u8) {
    code.put(&[0x48, 0xC7, 0x44, 0x24, 0x08, 0xFF, 0xFF, 0xFF, 0xFF]); // mov qword [rsp+8], -1
    code.put(&[0x48, 0x8B, 0x7C, 0x24, at, 0x48, 0x8D, 0x74, 0x24, 0x08]); // mov rdi, [rsp+at]; lea rsi, [rsp+8]
    code.call(Function::PthreadJoin);
    answered(code);
    code.put(&[0x48, 0x8B, 0x74, 0x24, 0x08]); // mov rsi, [rsp+8]
    code.show(b"%ld;");
}

/// mov qword [rsp+56], 0
pub(super) fn no_answers(code: &mut Code) {
    code.put(&[0x48, 0xC7, 0x44, 0x24, 0x38, 0, 0, 0, 0]);
}

/// mov ecx, value
const fn argument(value: u8) -> [u8; 5] {
    [0xB9, value, 0, 0, 0]
}

/// counts ecx down to 0 from `from`
fn spin(code: &mut Code, from: u32) {
    code.put(&[0xB9]); // mov ecx, from
    code.put(&from.to_le_bytes());
    code.put(&[0xFF, 0xC9, 0x75, 0xFC]); // dec ecx; jnz back
}

/// waits until the byte that `[register]` names is not 0 (`compare`: cmp byte [..], 0)
fn until_set(code: &mut Code, compare: &[u8]) {
    code.put(compare);
    let back = u8::try_from(compare.len()).map_or(0, |length| length.saturating_add(2).wrapping_neg());
    code.put(&[0x74, back]); // je compare
}

/// a routine whose argument points to a pthread_t, with a flag `flag` bytes further on. It joins
/// that thread, setting the flag before (`first`) or after, and returns what join answered.
fn joining(body: &mut Code, flag: u8, first: bool) {
    body.put(&[0x53, 0x48, 0x89, 0xFB]); // push rbx; mov rbx, rdi
    if first {
        body.put(&[0xC6, 0x43, flag, 0x01]); // mov byte [rbx+flag], 1
    }
    body.put(&[0x48, 0x8B, 0x3B, 0x31, 0xF6]); // mov rdi, [rbx]; xor esi, esi
    body.call(Function::PthreadJoin);
    if !first {
        body.put(&[0xC6, 0x43, flag, 0x01]); // mov byte [rbx+flag], 1
    }
    body.put(&[0x48, 0x63, 0xC0, 0x5B, 0xC3]); // movsxd rax, eax; pop rbx; ret
}

/// lea rax, [rdi+rdi]; ret
fn doubled(code: &mut Code) {
    code.put(&[0x48, 0x8D, 0x04, 0x3F, 0xC3]);
}

/// open of the file that is not there, or close of -1: each leaves its errno
fn fails(code: &mut Code, open: bool) {
    if open {
        code.text(0x3D, b"/private/tmp/kikizake-no-such-file");
        code.put(&[0x31, 0xF6]); // xor esi, esi
        code.call(Function::Open);
    } else {
        code.put(&[0xBF, 0xFF, 0xFF, 0xFF, 0xFF]); // mov edi, -1
        code.call(Function::Close);
    }
}

/// a destructor that prints the value it is given
pub(super) fn printing(code: &mut Code) {
    code.put(&[0x48, 0x83, 0xEC, 0x08, 0x48, 0x89, 0xFE]); // sub rsp, 8; mov rsi, rdi
    code.show(b"d%ld;");
    code.put(&[0x48, 0x83, 0xC4, 0x08, 0xC3]); // add rsp, 8; ret
}

/// pthread_key_create(rsp + at, destructor)
pub(super) fn key(code: &mut Code, at: u8, destructor: usize) {
    code.put(&[0x48, 0x8D, 0x7C, 0x24, at]); // lea rdi, [rsp+at]
    address(code, 0x35, destructor);
    code.call(Function::KeyCreate);
    code.shown_int();
}

/// pthread_setspecific([rsp + at], value)
fn set(code: &mut Code, at: u8, value: u8) {
    code.put(&[0x48, 0x8B, 0x7C, 0x24, at, 0xBE, value, 0, 0, 0]); // mov rdi, [rsp+at]; mov esi, value
    code.call(Function::SetSpecific);
}

/// pthread_getspecific([rsp + at]), printed
fn got(code: &mut Code, at: u8) {
    code.put(&[0x48, 0x8B, 0x7C, 0x24, at]); // mov rdi, [rsp+at]
    code.call(Function::GetSpecific);
    code.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
    code.show(b"%ld;");
}

impl Code {
    pub(super) fn threading(&mut self, what: Threading) {
        // [rsp] and [rsp+16]: threads or keys; [rsp+8]: a value
        self.put(&[0x48, 0x83, 0xEC, 0x40]); // sub rsp, 64
        no_answers(self);
        match what {
            Threading::Value => {
                let start = routine(self, doubled);
                create(self, 0, start, &argument(21));
                join(self, 0);
            }
            Threading::Twice => {
                let start = routine(self, doubled);
                create(self, 0, start, &argument(21));
                self.put(&[0x48, 0x8B, 0x3C, 0x24, 0x31, 0xF6]); // mov rdi, [rsp]; xor esi, esi
                self.call(Function::PthreadJoin);
                answered(self);
                join(self, 0);
            }
            Threading::Junk(value) => {
                self.put(&[0x48, 0xC7, 0x04, 0x24]); // mov qword [rsp], value
                self.put(&value.to_le_bytes());
                join(self, 0);
            }
            Threading::Errno => {
                // (the value is the errno the thread starts with, times 65536, plus its own)
                let start = routine(self, |body| {
                    body.put(&[0x53]); // push rbx
                    body.call(Function::Error);
                    body.put(&[0x8B, 0x18]); // mov ebx, [rax]
                    fails(body, false);
                    body.call(Function::Error);
                    body.put(&[0xC1, 0xE3, 0x10, 0x03, 0x18, 0x48, 0x63, 0xC3, 0x5B, 0xC3]); // shl ebx, 16; add ebx, [rax]; movsxd rax, ebx; pop rbx; ret
                });
                fails(self, true);
                create(self, 0, start, &argument(0));
                join(self, 0);
                self.call(Function::Error);
                self.put(&[0x8B, 0x30]); // mov esi, [rax]
                self.show(b"%d;");
            }
            Threading::Keys => {
                let destructor = routine(self, printing);
                let start = routine(self, |body| {
                    body.put(&[0x53, 0x48, 0x89, 0xFB, 0x48, 0x89, 0xDF]); // push rbx; mov rbx, rdi; mov rdi, rbx
                    body.call(Function::GetSpecific);
                    body.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
                    body.show(b"%ld;");
                    body.put(&[0x48, 0x89, 0xDF, 0xBE, 2, 0, 0, 0]); // mov rdi, rbx; mov esi, 2
                    body.call(Function::SetSpecific);
                    body.put(&[0x31, 0xC0, 0x5B, 0xC3]); // xor eax, eax; pop rbx; ret
                });
                key(self, 16, destructor);
                set(self, 16, 1);
                create(self, 0, start, &[0x48, 0x8B, 0x4C, 0x24, 0x10]); // mov rcx, [rsp+16]
                join(self, 0);
                got(self, 16);
            }
            Threading::Again => {
                // (the value of the key is the address of the key, which the destructor sets again)
                let destructor = routine(self, |body| {
                    body.put(&[0x53, 0x48, 0x89, 0xFB]); // push rbx; mov rbx, rdi
                    body.show(b"d;");
                    body.put(&[0x48, 0x8B, 0x3B, 0x48, 0x89, 0xDE]); // mov rdi, [rbx]; mov rsi, rbx
                    body.call(Function::SetSpecific);
                    body.put(&[0x5B, 0xC3]); // pop rbx; ret
                });
                let start = routine(self, |body| {
                    body.put(&[0x48, 0x83, 0xEC, 0x08, 0x48, 0x89, 0xFE, 0x48, 0x8B, 0x3F]); // sub rsp, 8; mov rsi, rdi; mov rdi, [rdi]
                    body.call(Function::SetSpecific);
                    body.put(&[0x31, 0xC0, 0x48, 0x83, 0xC4, 0x08, 0xC3]); // xor eax, eax; add rsp, 8; ret
                });
                key(self, 16, destructor);
                create(self, 0, start, &[0x48, 0x8D, 0x4C, 0x24, 0x10]); // lea rcx, [rsp+16]
                join(self, 0);
            }
            Threading::Order => {
                let destructor = routine(self, printing);
                // (the argument is the address of the two keys)
                let start = routine(self, |body| {
                    body.put(&[0x53, 0x48, 0x89, 0xFB, 0x48, 0x8B, 0x7B, 0x08, 0xBE, 22, 0, 0, 0]); // push rbx; mov rbx, rdi; mov rdi, [rbx+8]; mov esi, 22
                    body.call(Function::SetSpecific);
                    body.put(&[0x48, 0x8B, 0x3B, 0xBE, 11, 0, 0, 0]); // mov rdi, [rbx]; mov esi, 11
                    body.call(Function::SetSpecific);
                    body.put(&[0x31, 0xC0, 0x5B, 0xC3]); // xor eax, eax; pop rbx; ret
                });
                key(self, 16, destructor);
                key(self, 24, destructor);
                create(self, 0, start, &[0x48, 0x8D, 0x4C, 0x24, 0x10]); // lea rcx, [rsp+16]
                join(self, 0);
            }
            Threading::Exit => {
                let start = routine(self, |body| {
                    body.put(&[0x48, 0x83, 0xEC, 0x08]); // sub rsp, 8
                    body.show(b"in;");
                    body.edi(7);
                    body.call(Function::Exit);
                });
                create(self, 0, start, &argument(0));
                join(self, 0);
            }
            Threading::Many => {
                let start = routine(self, doubled);
                for (at, value) in [(16, 1), (24, 2), (32, 3), (40, 4)] {
                    create(self, at, start, &argument(value));
                }
                for at in [40, 32, 24, 16] {
                    join(self, at);
                }
            }
            Threading::Nested => {
                let inner = routine(self, doubled);
                let outer = routine(self, |body| {
                    body.put(&[0x48, 0x83, 0xEC, 0x48]); // sub rsp, 72
                    no_answers(body);
                    create(body, 0, inner, &argument(5));
                    join(body, 0);
                    body.put(&[0x48, 0x8B, 0x44, 0x24, 0x08, 0x48, 0x83, 0xC4, 0x48, 0xC3]); // mov rax, [rsp+8]; add rsp, 72; ret
                });
                create(self, 0, outer, &argument(0));
                join(self, 0);
            }
            // ([rsp+40] is a flag, which main waits for before it joins)
            Threading::Own => {
                let start = routine(self, |body| joining(body, 40, false));
                self.put(&[0xC6, 0x44, 0x24, 0x28, 0x00]); // mov byte [rsp+40], 0
                create(self, 0, start, &[0x48, 0x8D, 0x0C, 0x24]); // lea rcx, [rsp]
                until_set(self, &[0x80, 0x7C, 0x24, 0x28, 0x00]);
                join(self, 0);
            }
            Threading::Mutex(kind) => {
                // (the thread is at [rsp], the attributes at [rsp+0x40], the mutex at [rsp+0x50])
                self.put(&[0x48, 0x81, 0xEC, 0xA0, 0, 0, 0]); // sub rsp, 160
                no_answers(self);
                self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x40]); // lea rdi, [rsp+0x40]
                self.call(Function::MutexAttrInit);
                self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x40, 0xBE, kind, 0, 0, 0]); // lea rdi, [rsp+0x40]; mov esi, kind
                self.call(Function::MutexAttrSetType);
                self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x50, 0x48, 0x8D, 0x74, 0x24, 0x40]); // lea rdi, [rsp+0x50]; lea rsi, [rsp+0x40]
                self.call(Function::MutexInit);
                self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x50]); // lea rdi, [rsp+0x50]
                self.call(Function::MutexLock);
                self.shown_int();
                let start = routine(self, |body| {
                    body.put(&[0x53, 0x48, 0x89, 0xFB]); // push rbx; mov rbx, rdi
                    for (function, format) in [(Function::MutexTryLock, true), (Function::MutexUnlock, true)] {
                        body.put(&[0x48, 0x89, 0xDF]); // mov rdi, rbx
                        body.call(function);
                        if format {
                            body.shown_int();
                        }
                    }
                    body.put(&[0xC6, 0x43, 0x40, 0x01]); // mov byte [rbx+0x40], 1
                    body.put(&[0x48, 0x89, 0xDF]); // mov rdi, rbx
                    body.call(Function::MutexLock);
                    body.show(b"t;");
                    body.put(&[0x48, 0x89, 0xDF]); // mov rdi, rbx
                    body.call(Function::MutexUnlock);
                    body.put(&[0x31, 0xC0, 0x5B, 0xC3]); // xor eax, eax; pop rbx; ret
                });
                self.put(&[0xC6, 0x84, 0x24, 0x90, 0, 0, 0, 0]); // mov byte [rsp+0x90], 0
                self.put(&[0x48, 0x8D, 0x4C, 0x24, 0x50]); // lea rcx, [rsp+0x50]
                create(self, 0, start, &[]);
                // (the thread has tried and let go, and then reaches the wait before main lets go)
                until_set(self, &[0x80, 0xBC, 0x24, 0x90, 0, 0, 0, 0x00]); // cmp byte [rsp+0x90], 0
                spin(self, 300_000);
                self.show(b"m;");
                self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x50]); // lea rdi, [rsp+0x50]
                self.call(Function::MutexUnlock);
                join(self, 0);
                self.put(&[0x48, 0x81, 0xC4, 0xA0, 0, 0, 0]); // add rsp, 160
            }
            Threading::Semaphore => {
                // (the thread is at [rsp], the semaphore at [rsp+0x40])
                self.put(&[0x48, 0x81, 0xEC, 0xA0, 0, 0, 0]); // sub rsp, 160
                no_answers(self);
                self.put(&[0x31, 0xFF]); // xor edi, edi
                self.call(Function::SemaphoreCreate);
                self.put(&[0x48, 0x89, 0x44, 0x24, 0x40]); // mov [rsp+0x40], rax
                let start = routine(self, |body| {
                    body.put(&[0x53, 0x41, 0x54, 0x50, 0x48, 0x89, 0xFB]); // push rbx; push r12; push rax; mov rbx, rdi
                    body.put(&[0x31, 0xFF]); // xor edi, edi
                    body.call(Function::SemaphoreCreate);
                    body.put(&[0x49, 0x89, 0xC4]); // mov r12, rax
                    body.put(&[0x31, 0xFF, 0xBE, 0x00, 0xE1, 0xF5, 0x05]); // xor edi, edi; mov esi, 100000000
                    body.call(Function::DispatchTime);
                    body.put(&[0x4C, 0x89, 0xE7, 0x48, 0x89, 0xC6]); // mov rdi, r12; mov rsi, rax
                    body.call(Function::SemaphoreWait);
                    body.put(&[0x48, 0x89, 0xDF]); // mov rdi, rbx
                    body.call(Function::SemaphoreSignal);
                    body.put(&[0x59, 0x41, 0x5C, 0x5B, 0xC3]); // pop rcx; pop r12; pop rbx; ret
                });
                create(self, 0, start, &[0x48, 0x8B, 0x4C, 0x24, 0x40]); // mov rcx, [rsp+0x40]
                self.put(&[0x48, 0x8B, 0x7C, 0x24, 0x40, 0x48, 0xC7, 0xC6, 0xFF, 0xFF, 0xFF, 0xFF]); // mov rdi, [rsp+0x40]; mov rsi, -1
                self.call(Function::SemaphoreWait);
                self.shown_int();
                join(self, 0);
                self.put(&[0x48, 0x81, 0xC4, 0xA0, 0, 0, 0]); // add rsp, 160
            }
            Threading::Both => {
                // (the slow thread ends some time after the other has said that it is about to join)
                let slow = routine(self, |body| {
                    until_set(body, &[0x80, 0x3F, 0x00]);
                    spin(body, 3_000_000);
                    body.put(&[0xB8, 7, 0, 0, 0, 0xC3]); // mov eax, 7; ret
                });
                let other = routine(self, |body| joining(body, 24, true));
                self.put(&[0xC6, 0x44, 0x24, 0x28, 0x00]); // mov byte [rsp+40], 0
                create(self, 16, slow, &[0x48, 0x8D, 0x4C, 0x24, 0x28]); // lea rcx, [rsp+40]
                create(self, 24, other, &[0x48, 0x8D, 0x4C, 0x24, 0x10]); // lea rcx, [rsp+16]
                until_set(self, &[0x80, 0x7C, 0x24, 0x28, 0x00]);
                spin(self, 300_000);
                join(self, 16);
                join(self, 24);
            }
            Threading::Deep(depth) => {
                let start = routine(self, |body| {
                    body.put(&[0xC6, 0x84, 0x24]); // mov byte [rsp - depth], 1
                    body.put(&depth.wrapping_neg().to_le_bytes());
                    body.put(&[1, 0xB8, 1, 0, 0, 0, 0xC3]); // mov eax, 1; ret
                });
                create(self, 0, start, &argument(0));
                join(self, 0);
            }
        }
        self.put(&[0x48, 0x83, 0xC4, 0x40]); // add rsp, 64
    }
}

impl super::Run {
    /// What macOS prints for a case of threads, and how the program ends when it does not reach
    /// the end of `main`.
    pub(super) fn threaded(&mut self, what: Threading) -> Option<String> {
        match what {
            Threading::Value => self.printed("0;0;42;"),
            Threading::Twice => self.printed("0;0;0;3;-1;"),
            Threading::Junk(_) => self.printed("0;3;-1;"),
            Threading::Errno => self.printed("0;0;9;2;"),
            Threading::Keys => self.printed("0;0;d2;0;0;0;1;"),
            Threading::Again => self.printed("0;d;d;d;d;0;0;0;"),
            Threading::Order => self.printed("0;0;d11;d22;0;0;0;"),
            Threading::Exit => {
                self.printed("in;");
                return Some(self.exit(7));
            }
            Threading::Many => self.printed("0;0;8;0;0;6;0;0;4;0;0;2;"),
            Threading::Nested => self.printed("0;0;10;0;0;10;"),
            Threading::Own => self.printed("0;0;11;"),
            Threading::Both => self.printed("0;22;-1;0;0;0;"),
            Threading::Semaphore => self.printed("0;0;0;1;"),
            Threading::Mutex(1) => self.printed("0;16;1;m;t;0;0;0;"),
            Threading::Mutex(_) => self.printed("0;16;0;t;m;0;0;0;"),
            Threading::Deep(depth) if depth < 524_288 => self.printed("0;0;1;"),
            Threading::Deep(_) => return Some("signal 11".to_owned()),
        }
        None
    }
}
