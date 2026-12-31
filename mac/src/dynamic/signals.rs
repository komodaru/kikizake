//! The cases of signals: the code of their `main` and of their handlers, and what macOS prints
//! for them.
//!
//! The frame of `main`: the `struct sigaction` to set at [rsp] (handler, mask, flags), the one
//! read back at [rsp+16], a signal set at [rsp+32], the set read back at [rsp+36], a `stack_t`
//! at [rsp+48] and the one read back at [rsp+80].

use super::threading::{address, create, join, routine};
use super::{Code, Function};

/// What a handler does after it has printed which signal it got.
#[derive(Clone, Copy, Debug)]
pub(super) struct Handled {
    /// `sa_mask`
    pub mask: u32,
    /// `sa_flags`
    pub flags: u32,
}

/// An instruction that faults, and where.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fault {
    /// `mov eax, [rcx]` of an address where nothing is
    Read(u64),
    /// `mov [rcx], eax` of an address where nothing is
    Write(u64),
    /// `mov [rcx], eax` of the code itself, which may be read only
    WriteCode,
    /// `div ecx` with ecx = 0
    Divide,
    /// `ud2`
    Undefined,
    /// `int3`
    Breakpoint,
}

/// What a process does with SIGPIPE.
#[derive(Clone, Copy, Debug)]
pub(super) enum Reader {
    Handled,
    Ignored,
    Default,
}

/// What a case of signals does.
#[derive(Clone, Copy, Debug)]
pub(super) enum Signals {
    /// sigaction reads back what was set, and refuses some numbers
    Old,
    /// SIG_IGN, then raise and kill
    Ignored,
    /// a handler runs for raise, and prints the mask that it runs under
    Handled(Handled),
    /// a handler that raises another signal
    Nested(Handled, i32),
    /// a handler that puts another handler in its place and raises its own signal
    Again(Handled),
    /// the flags that sigaction keeps for SIGCHLD
    Child,
    /// a blocked signal waits until it is unblocked
    Pending,
    /// SA_RESETHAND: the second raise has the default action
    Reset,
    /// SA_SIGINFO: what a handler of raise is given
    Info,
    /// sigaltstack and SA_ONSTACK
    Stack,
    /// sigaltstack with SS_DISABLE, and SA_ONSTACK then
    NoStack,
    /// a handler of a fault reads what it is given, and goes on past the instruction
    Fault(Fault, i32),
    /// a handler of a fault that puts the default action back and returns
    FaultReturns,
    /// where the frame of a handler lies, for every alignment of the interrupted RSP
    Aligned,
    /// SIGPIPE of a write to a pipe whose reader is closed, with a handler, ignored or default
    Pipe(Reader),
    /// a thread sends the process a signal while main waits for it to end; which thread's mask the
    /// handler runs under tells which thread it ran on. `true`: main blocks the signal first
    FromThread(bool),
    /// a thread inherits the mask of the thread that made it, and blocks more with
    /// pthread_sigmask (`true`) or sigprocmask
    ThreadMask(bool),
}

impl Code {
    /// mov [rsp], `handler`; mov [rsp+8], mask; mov [rsp+12], flags
    fn action(&mut self, handler: usize, how: Handled) {
        address(self, 0x05, handler); // lea rax, [the handler]
        self.put(&[0x48, 0x89, 0x04, 0x24]);
        self.action_words(how);
    }

    fn action_words(&mut self, how: Handled) {
        self.put(&[0xC7, 0x44, 0x24, 0x08]);
        self.put(&how.mask.to_le_bytes());
        self.put(&[0xC7, 0x44, 0x24, 0x0C]);
        self.put(&how.flags.to_le_bytes());
    }

    /// sigaction of SIG_DFL (0) or SIG_IGN (1)
    fn plain(&mut self, signal: i32, handler: u8) {
        self.put(&[0x48, 0xC7, 0x04, 0x24, handler, 0, 0, 0]); // mov qword [rsp], handler
        self.action_words(Handled { mask: 0, flags: 0 });
        self.set(signal);
    }

    fn edi_int(&mut self, value: i32) {
        self.put(&[0xBF]);
        self.put(&value.to_le_bytes());
    }

    /// sigaction(signal, [rsp], NULL)
    fn set(&mut self, signal: i32) {
        self.edi_int(signal);
        self.put(&[0x48, 0x89, 0xE6, 0x31, 0xD2]); // mov rsi, rsp; xor edx, edx
        self.call(Function::Sigaction);
    }

    /// print what sigaction(signal, NULL, [rsp+16]) gives and reads: whether there is a handler,
    /// the mask and the flags
    fn read_back(&mut self, signal: i32) {
        self.put(&[0x48, 0xC7, 0x44, 0x24, 0x10, 0x07, 0, 0, 0]); // mov qword [rsp+16], 7
        self.put(&[0xC7, 0x44, 0x24, 0x18, 0, 0, 0, 0]); // mov dword [rsp+24], 0
        self.put(&[0xC7, 0x44, 0x24, 0x1C, 0, 0, 0, 0]); // mov dword [rsp+28], 0
        self.edi_int(signal);
        self.put(&[0x31, 0xF6, 0x48, 0x8D, 0x54, 0x24, 0x10]); // xor esi, esi; lea rdx, [rsp+16]
        self.call(Function::Sigaction);
        self.shown_with_errno();
        // xor esi, esi; cmp qword [rsp+16], 1; seta sil
        self.put(&[0x31, 0xF6, 0x48, 0x83, 0x7C, 0x24, 0x10, 0x01, 0x40, 0x0F, 0x97, 0xC6]);
        self.put(&[0x8B, 0x54, 0x24, 0x18, 0x8B, 0x4C, 0x24, 0x1C]); // mov edx, [rsp+24]; mov ecx, [rsp+28]
        self.show(b"%d,%x,%x;");
    }

    /// print EAX, and errno when it is -1
    fn shown_with_errno(&mut self) {
        self.put(&[0x50, 0x50]); // push rax; push rax
        self.shown_int();
        self.put(&[0x58, 0x58, 0x83, 0xF8, 0xFF]); // pop rax; pop rax; cmp eax, -1
        let mut errno = Code(Vec::new());
        // (the slots are relative to where the code lies)
        let start = self.0.len().saturating_add(2);
        errno.0.resize(start, 0);
        errno.call(Function::Error);
        errno.put(&[0x8B, 0x30]); // mov esi, [rax]
        errno.show(b"e%d;");
        let errno = errno.0.split_off(start);
        self.put(&[0x75, u8::try_from(errno.len()).unwrap_or(0)]); // jne past
        self.put(&errno);
    }

    /// print the mask of the thread
    fn show_mask(&mut self) {
        self.put(&[0x48, 0x83, 0xEC, 0x10, 0x31, 0xFF, 0x31, 0xF6, 0x48, 0x89, 0xE2]); // sub rsp, 16; xor edi, edi; xor esi, esi; mov rdx, rsp
        self.call(Function::Sigprocmask);
        self.put(&[0x8B, 0x34, 0x24, 0x48, 0x83, 0xC4, 0x10]); // mov esi, [rsp]; add rsp, 16
        self.show(b"m%x;");
    }

    /// sigprocmask(how, &set, &[rsp+36]), and print what it gives and the old mask
    fn mask(&mut self, how: u8, set: u32) {
        self.masked(Function::Sigprocmask, how, set);
    }

    fn masked(&mut self, function: Function, how: u8, set: u32) {
        self.put(&[0xC7, 0x44, 0x24, 0x20]); // mov dword [rsp+32], set
        self.put(&set.to_le_bytes());
        self.edi(how);
        self.put(&[0x48, 0x8D, 0x74, 0x24, 0x20, 0x48, 0x8D, 0x54, 0x24, 0x24]); // lea rsi, [rsp+32]; lea rdx, [rsp+36]
        self.call(function);
        self.shown_with_errno();
        self.put(&[0x8B, 0x74, 0x24, 0x24]); // mov esi, [rsp+36]
        self.show(b"o%x;");
    }

    fn raise_shown(&mut self, signal: i32) {
        self.edi_int(signal);
        self.call(Function::Raise);
        self.shown_with_errno();
    }

    fn flush(&mut self) {
        self.stream(0x3D, Function::Stdout);
        self.call(Function::Fflush);
    }
}

/// `void h(int)`: print the signal and the mask
fn printing(code: &mut Code) -> usize {
    routine(code, |body| {
        body.put(&[0x53, 0x89, 0xFE]); // push rbx; mov esi, edi
        body.show(b"h%d;");
        body.show_mask();
        body.put(&[0x5B, 0xC3]); // pop rbx; ret
    })
}

/// `void h(int)` that, for `signal`, raises `other` and prints before and after
fn raising(code: &mut Code, other: i32) -> usize {
    routine(code, |body| {
        body.put(&[0x53, 0x89, 0xFB, 0x89, 0xFE]); // push rbx; mov ebx, edi; mov esi, edi
        body.show(b"(%d;");
        // (a handler of the raised signal does not raise again: it is the other handler, or it
        // runs after this one has returned)
        body.put(&[0x48, 0x8D, 0x05, 0, 0, 0, 0]); // lea rax, [rip]
        body.put(&[0x81, 0xFB]); // cmp ebx, other
        body.put(&other.to_le_bytes());
        let mut inner = Code(Vec::new());
        let start = body.0.len().saturating_add(2);
        inner.0.resize(start, 0);
        inner.raise_shown(other);
        let inner = inner.0.split_off(start);
        body.put(&[0x74, u8::try_from(inner.len()).unwrap_or(0)]); // je past
        body.put(&inner);
        body.put(&[0x89, 0xDE]); // mov esi, ebx
        body.show(b")%d;");
        body.put(&[0x5B, 0xC3]); // pop rbx; ret
    })
}

/// The start of a handler of three arguments: ebx the signal, r12 the siginfo, r13 the context.
fn given(body: &mut Code) {
    body.put(&[0x53, 0x41, 0x54, 0x41, 0x55]); // push rbx; push r12; push r13
    body.put(&[0x89, 0xFB, 0x49, 0x89, 0xF4, 0x49, 0x89, 0xD5]); // mov ebx, edi; mov r12, rsi; mov r13, rdx
}

const GIVEN_END: [u8; 6] = [0x41, 0x5D, 0x41, 0x5C, 0x5B, 0xC3]; // pop r13; pop r12; pop rbx; ret

/// print the fields of the siginfo and of the context that do not hold addresses
fn show_given(body: &mut Code) {
    body.put(&[0x89, 0xDE, 0x41, 0x8B, 0x14, 0x24, 0x41, 0x8B, 0x4C, 0x24, 0x04]); // mov esi, ebx; mov edx, [r12]; mov ecx, [r12+4]
    body.show(b"s%d,%d,%d;");
    body.put(&[0x41, 0x8B, 0x74, 0x24, 0x08, 0x41, 0x8B, 0x54, 0x24, 0x14]); // mov esi, [r12+8]; mov edx, [r12+20]
    body.show(b"c%d,%d;");
    body.put(&[0x49, 0x8B, 0x74, 0x24, 0x20, 0x49, 0x8B, 0x54, 0x24, 0x28]); // mov rsi, [r12+32]; mov rdx, [r12+40]
    body.show(b"v%lx,%lx;");
    body.put(&[0x41, 0x8B, 0x75, 0x00, 0x41, 0x8B, 0x55, 0x04, 0x41, 0x8B, 0x4D, 0x18]); // mov esi, [r13]; mov edx, [r13+4]; mov ecx, [r13+24]
    body.show(b"u%d,%x,%d;");
    body.put(&[0x49, 0x8B, 0x75, 0x20, 0x49, 0x8B, 0x55, 0x28]); // mov rsi, [r13+32]; mov rdx, [r13+40]
    body.show(b"l%lx,%ld;");
}

/// `void h(int, siginfo_t *, void *)` of raise
fn informed(code: &mut Code) -> usize {
    routine(code, |body| {
        given(body);
        show_given(body);
        for (own, at) in [(Function::Getpid, 12), (Function::Getuid, 16)] {
            body.call(own);
            body.put(&[0x31, 0xF6, 0x41, 0x3B, 0x44, 0x24, at, 0x40, 0x0F, 0x94, 0xC6]); // xor esi, esi; cmp eax, [r12+at]; sete sil
            body.show(b"%d;");
        }
        body.put(&[0x49, 0x8B, 0x74, 0x24, 0x18]); // mov rsi, [r12+24]
        body.put(&[0x48, 0x85, 0xF6, 0x40, 0x0F, 0x95, 0xC6, 0x40, 0x0F, 0xB6, 0xF6]); // test rsi, rsi; setne sil; movzx esi, sil
        body.show(b"a%d;");
        body.put(&[0x49, 0x8B, 0x45, 0x30, 0x49, 0x8B, 0x74, 0x24, 0x18, 0x48, 0x2B, 0xB0, 0x90, 0, 0, 0]); // mov rax, [r13+48]; mov rsi, [r12+24]; sub rsi, [rax+144]
        body.show(b"d%ld;");
        body.put(&[0x41, 0xC7, 0x45, 0x04, 4, 0, 0, 0]); // mov dword [r13+4], 4
        body.put(&GIVEN_END);
    })
}

/// `void h(int, siginfo_t *, void *)` of a fault: print what it is given, then move RIP `past`
/// bytes on, and leave 77 in RAX and another value in XMM0
fn mending(code: &mut Code, past: u8, compare_rcx: bool) -> usize {
    routine(code, |body| {
        given(body);
        show_given(body);
        body.put(&[0x49, 0x8B, 0x45, 0x30, 0x0F, 0xB7, 0x30, 0x8B, 0x50, 0x04]); // mov rax, [r13+48]; movzx esi, word [rax]; mov edx, [rax+4]
        body.show(b"t%d,%x;");
        // the address of the fault: from RCX, from RIP, or as it is
        body.put(&[0x49, 0x8B, 0x45, 0x30, 0x49, 0x8B, 0x74, 0x24, 0x18]); // mov rax, [r13+48]; mov rsi, [r12+24]
        if compare_rcx {
            body.put(&[0x48, 0x2B, 0x70, 0x20]); // sub rsi, [rax+32]
            body.put(&[0x48, 0x8B, 0x50, 0x08, 0x48, 0x2B, 0x50, 0x20]); // mov rdx, [rax+8]; sub rdx, [rax+32]
        } else {
            body.put(&[0x48, 0x2B, 0xB0, 0x90, 0, 0, 0]); // sub rsi, [rax+144]
            body.put(&[0x48, 0x8B, 0x50, 0x08]); // mov rdx, [rax+8]
        }
        body.show(b"f%lx,%lx;");
        body.put(&[0x49, 0x8B, 0x45, 0x30]); // mov rax, [r13+48]
        body.put(&[0x48, 0x83, 0x80, 0x90, 0, 0, 0, past]); // add qword [rax+144], past
        body.put(&[0x48, 0xC7, 0x40, 0x10, 77, 0, 0, 0]); // mov qword [rax+16], 77
        body.put(&[0x66, 0x0F, 0xEF, 0xC0]); // pxor xmm0, xmm0
        body.show_mask();
        body.put(&GIVEN_END);
    })
}

/// The instruction of a fault, with RCX set for it.
fn faulting(code: &mut Code, fault: Fault) {
    match fault {
        Fault::Read(at) | Fault::Write(at) => {
            code.put(&[0x48, 0xB9]); // mov rcx, at
            code.put(&at.to_le_bytes());
        }
        Fault::WriteCode => code.put(&[0x48, 0x8D, 0x0D, 0, 0, 0, 0]), // lea rcx, [rip]
        Fault::Divide | Fault::Undefined | Fault::Breakpoint => code.put(&[0x31, 0xC9]), // xor ecx, ecx
    }
    code.put(&[0xB8, 5, 0, 0, 0, 0x31, 0xD2]); // mov eax, 5; xor edx, edx
    match fault {
        Fault::Read(_) => code.put(&[0x8B, 0x01]),
        Fault::Write(_) | Fault::WriteCode => code.put(&[0x89, 0x01]),
        Fault::Divide => code.put(&[0xF7, 0xF1]),
        Fault::Undefined => code.put(&[0x0F, 0x0B]),
        Fault::Breakpoint => code.put(&[0xCC]),
    }
}

/// What the handler of a fault has left: RAX, XMM0 and the red zone below RSP.
fn after_fault(code: &mut Code) {
    // mov [rsp+200], eax; movq rax, xmm0; mov [rsp+208], rax
    code.put(&[0x89, 0x84, 0x24, 200, 0, 0, 0, 0x66, 0x48, 0x0F, 0x7E, 0xC0, 0x48, 0x89, 0x84, 0x24, 208, 0, 0, 0]);
    code.put(&[0x48, 0x8B, 0x4C, 0x24, 0x88]); // mov rcx, [rsp-120]
    code.put(&[0x8B, 0xB4, 0x24, 200, 0, 0, 0, 0x48, 0x8B, 0x94, 0x24, 208, 0, 0, 0]); // mov esi, [rsp+200]; mov rdx, [rsp+208]
    code.show(b"r%d,%lx,%lx;");
    }

impl Code {
    pub(super) fn signals(&mut self, signals: Signals) {
        self.put(&[0x48, 0x81, 0xEC, 0x00, 0x01, 0, 0]); // sub rsp, 256
        match signals {
            Signals::Old => {
                let handler = printing(self);
                self.action(handler, Handled { mask: u32::MAX, flags: 0x7F });
                self.set(2);
                self.shown_with_errno();
                self.read_back(2);
                for signal in [9, 17, 0, 32, -1] {
                    self.set(signal);
                    self.shown_with_errno();
                    self.read_back(signal);
                }
                self.plain(9, 0);
                self.shown_with_errno();
                self.plain(9, 1);
                self.shown_with_errno();
            }
            Signals::Ignored => {
                self.plain(15, 1);
                self.raise_shown(15);
                self.call(Function::Getpid);
                self.put(&[0x89, 0xC7, 0xBE, 15, 0, 0, 0]); // mov edi, eax; mov esi, 15
                self.call(Function::Kill);
                self.shown_with_errno();
                self.plain(2, 1);
                self.call(Function::Getpid);
                self.put(&[0x89, 0xC7, 0xBE, 0, 0, 0, 0]); // mov edi, eax; mov esi, 0
                self.call(Function::Kill);
                self.shown_with_errno();
                self.call(Function::Getpid);
                self.put(&[0x89, 0xC7, 0xBE, 32, 0, 0, 0]); // mov edi, eax; mov esi, 32
                self.call(Function::Kill);
                self.shown_with_errno();
            }
            Signals::Handled(how) => {
                let handler = printing(self);
                self.action(handler, how);
                self.set(30);
                self.raise_shown(30);
                self.raise_shown(30);
                self.show_mask();
                self.read_back(30);
            }
            Signals::Nested(how, other) => {
                let handler = raising(self, other);
                self.action(handler, how);
                self.set(30);
                self.set(31);
                self.raise_shown(30);
                self.show_mask();
            }
            Signals::Pending => {
                let handler = printing(self);
                self.action(handler, Handled { mask: 0, flags: 0 });
                self.set(30);
                self.set(31);
                self.mask(1, 1 << 29 | 1 << 30 | 1 << 8);
                self.raise_shown(31);
                self.raise_shown(30);
                self.raise_shown(30);
                self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x28]); // lea rdi, [rsp+40]
                self.call(Function::Sigpending);
                self.shown_with_errno();
                self.put(&[0x8B, 0x74, 0x24, 0x28]); // mov esi, [rsp+40]
                self.show(b"p%x;");
                self.mask(2, u32::MAX);
                self.show_mask();
                // (SIG_BLOCK of everything, and of a how that is none of the three)
                self.mask(3, u32::MAX);
                self.show_mask();
                self.mask(3, 0);
                self.mask(9, 1);
            }
            Signals::Reset => {
                let handler = printing(self);
                self.action(handler, Handled { mask: 0, flags: 4 });
                self.set(30);
                self.raise_shown(30);
                self.read_back(30);
                self.flush();
                self.raise_shown(30);
            }
            Signals::Info => {
                let handler = informed(self);
                self.action(handler, Handled { mask: 1 << 30, flags: 0x40 });
                self.set(30);
                self.mask(1, 1);
                self.raise_shown(30);
                self.show_mask();
            }
            Signals::Stack => self.alternate(false),
            Signals::NoStack => self.alternate(true),
            Signals::Fault(fault, signal) => {
                let (past, compare_rcx) = match fault {
                    Fault::Breakpoint => (0, false),
                    Fault::Divide | Fault::Undefined => (2, false),
                    Fault::Read(_) | Fault::Write(_) | Fault::WriteCode => (2, true),
                };
                let handler = mending(self, past, compare_rcx);
                self.action(handler, Handled { mask: 0, flags: 0x40 });
                self.set(signal);
                self.put(&[0x49, 0xB8, 0x34, 0x12, 0, 0, 0, 0, 0, 0, 0x66, 0x49, 0x0F, 0x6E, 0xC0]); // mov r8, 0x1234; movq xmm0, r8
                self.put(&[0x48, 0xC7, 0x44, 0x24, 0x88, 99, 0, 0, 0]); // mov qword [rsp-120], 99
                faulting(self, fault);
                after_fault(self);
                self.show_mask();
            }
            Signals::FaultReturns => {
                let handler = routine(self, |body| {
                    body.put(&[0x53, 0x89, 0xFB, 0x89, 0xFE]); // push rbx; mov ebx, edi; mov esi, edi
                    body.show(b"h%d;");
                    body.put(&[0x89, 0xDF, 0x31, 0xF6]); // mov edi, ebx; xor esi, esi
                    body.call(Function::Signal);
                            body.put(&[0x5B, 0xC3]); // pop rbx; ret
                });
                self.action(handler, Handled { mask: 0, flags: 0 });
                self.set(11);
                self.set(10);
                faulting(self, Fault::Read(16));
                self.show(b"n;");
            }
            Signals::Again(how) => {
                let second = printing(self);
                let first = routine(self, |body| {
                    body.put(&[0x53, 0x89, 0xFB, 0x89, 0xFE]); // push rbx; mov ebx, edi; mov esi, edi
                    body.show(b"(%d;");
                    body.put(&[0x89, 0xDF]); // mov edi, ebx
                    address(body, 0x35, second); // lea rsi, [the second handler]
                    body.call(Function::Signal);
                    body.put(&[0x89, 0xDF]); // mov edi, ebx
                    body.call(Function::Raise);
                    body.shown_with_errno();
                    body.put(&[0x89, 0xDE]); // mov esi, ebx
                    body.show(b")%d;");
                    body.put(&[0x5B, 0xC3]); // pop rbx; ret
                });
                self.action(first, how);
                self.set(30);
                self.raise_shown(30);
                self.show_mask();
            }
            Signals::Child => {
                let handler = printing(self);
                self.action(handler, Handled { mask: 0, flags: 0x7F });
                self.set(20);
                self.shown_with_errno();
                self.read_back(20);
                // (what signal() sets)
                self.edi(3);
                address(self, 0x35, handler); // lea rsi, [the handler]
                self.call(Function::Signal);
                self.read_back(3);
            }
            Signals::Aligned => {
                let handler = routine(self, |body| {
                    given(body);
                    // RSP and the frame: what the interrupted RSP is from the region that uc_stack
                    // names, the low bits of both, and where the context lies in the region
                    body.put(&[0x49, 0x8B, 0x45, 0x30, 0x48, 0x8B, 0x70, 0x48, 0x49, 0x2B, 0x75, 0x08]); // mov rax, [r13+48]; mov rsi, [rax+72]; sub rsi, [r13+8]
                    body.put(&[0x49, 0x8B, 0x55, 0x08, 0x48, 0x83, 0xE2, 0x0F, 0x4C, 0x89, 0xE9, 0x49, 0x2B, 0x4D, 0x08]); // mov rdx, [r13+8]; and rdx, 15; mov rcx, r13; sub rcx, [r13+8]
                    body.show(b"g%lx,%lx,%lx;");
                    body.put(&[0x49, 0x8B, 0x45, 0x30, 0x48, 0x83, 0x80, 0x90, 0, 0, 0, 2]); // mov rax, [r13+48]; add qword [rax+144], 2
                    body.put(&GIVEN_END);
                });
                self.action(handler, Handled { mask: 0, flags: 0x40 });
                self.set(11);
                self.put(&[0x45, 0x31, 0xFF]); // xor r15d, r15d
                let again = self.0.len();
                self.put(&[0x4C, 0x29, 0xFC]); // sub rsp, r15
                faulting(self, Fault::Read(16));
                self.put(&[0x4C, 0x01, 0xFC, 0x49, 0xFF, 0xC7, 0x49, 0x83, 0xFF, 0x10]); // add rsp, r15; inc r15; cmp r15, 16
                let back = self.0.len().saturating_add(2).saturating_sub(again);
                self.put(&[0x75, u8::try_from(back).map_or(0, u8::wrapping_neg)]); // jne again
            }
            Signals::Pipe(how) => {
                let handler = informed(self);
                match how {
                    Reader::Handled => {
                        self.action(handler, Handled { mask: 0, flags: 0x40 });
                        self.set(13);
                    }
                    Reader::Ignored => self.plain(13, 1),
                    Reader::Default => {}
                }
                self.put(&[0x48, 0x8D, 0x7C, 0x24, 0x60]); // lea rdi, [rsp+96]
                self.call(Function::Pipe);
                self.shown_with_errno();
                self.put(&[0x8B, 0x7C, 0x24, 0x60]); // mov edi, [rsp+96]
                self.call(Function::Close);
                self.flush();
                self.put(&[0x8B, 0x7C, 0x24, 0x64, 0x48, 0x8D, 0x74, 0x24, 0x60, 0xBA, 1, 0, 0, 0]); // mov edi, [rsp+100]; lea rsi, [rsp+96]; mov edx, 1
                self.call(Function::Write);
                self.shown_with_errno();
                self.show_mask();
            }
            Signals::FromThread(held) => {
                let handler = printing(self);
                let start = routine(self, |body| {
                    body.put(&[0x48, 0x81, 0xEC, 0x38, 0, 0, 0]); // sub rsp, 56
                    body.masked(Function::PthreadSigmask, 1, 4);
                    body.call(Function::Getpid);
                    body.put(&[0x89, 0xC7, 0xBE, 30, 0, 0, 0]); // mov edi, eax; mov esi, 30
                    body.call(Function::Kill);
                    body.shown_with_errno();
                    body.show(b"t;");
                    body.put(&[0x31, 0xC0, 0x48, 0x81, 0xC4, 0x38, 0, 0, 0, 0xC3]); // xor eax, eax; add rsp, 56; ret
                });
                self.action(handler, Handled { mask: 0, flags: 0 });
                self.set(30);
                if held {
                    self.masked(Function::PthreadSigmask, 1, 1 << 29);
                }
                self.put(&[0xC7, 0x44, 0x24, 0x38, 0, 0, 0, 0]); // mov dword [rsp+56], 0
                create(self, 64, start, &[]);
                join(self, 64);
                self.show(b"m;");
            }
            Signals::ThreadMask(own) => {
                let start = routine(self, |body| {
                    body.put(&[0x48, 0x81, 0xEC, 0x38, 0, 0, 0]); // sub rsp, 56
                    body.show_mask();
                    body.masked(if own { Function::PthreadSigmask } else { Function::Sigprocmask }, 1, 4);
                    body.show_mask();
                    body.put(&[0x31, 0xC0, 0x48, 0x81, 0xC4, 0x38, 0, 0, 0, 0xC3]); // xor eax, eax; add rsp, 56; ret
                });
                self.mask(1, 2);
                self.put(&[0xC7, 0x44, 0x24, 0x38, 0, 0, 0, 0]); // mov dword [rsp+56], 0
                create(self, 64, start, &[]);
                join(self, 64);
                self.show_mask();
            }
        }
        self.put(&[0x48, 0x81, 0xC4, 0x00, 0x01, 0, 0]); // add rsp, 256
    }

    /// sigaltstack at [rsp+48] (ss_sp, ss_size, ss_flags), what it was at [rsp+80]
    fn alternate(&mut self, disabled: bool) {
        let query = |code: &mut Code, from: u8| {
            code.put(&[0x48, 0xC7, 0x44, 0x24, from, 0x07, 0, 0, 0]); // mov qword [rsp+from], 7
            code.put(&[0x48, 0xC7, 0x44, 0x24, from.saturating_add(8), 0x07, 0, 0, 0]);
            code.put(&[0xC7, 0x44, 0x24, from.saturating_add(16), 0x07, 0, 0, 0]);
            code.put(&[0x31, 0xFF, 0x48, 0x8D, 0x74, 0x24, from]); // xor edi, edi; lea rsi, [rsp+from]
            code.call(Function::Sigaltstack);
            code.shown_with_errno();
            // xor esi, esi; cmp qword [rsp+from], 0; setne sil; mov rdx, [rsp+from+8]; mov ecx, [rsp+from+16]
            code.put(&[0x31, 0xF6, 0x48, 0x83, 0x7C, 0x24, from, 0x00, 0x40, 0x0F, 0x95, 0xC6]);
            code.put(&[0x48, 0x8B, 0x54, 0x24, from.saturating_add(8), 0x8B, 0x4C, 0x24, from.saturating_add(16)]);
            code.show(b"k%d,%lx,%x;");
        };
        // set(size, flags) of the region at [rsp+120]
        let set = |code: &mut Code, size: u32, flags: u8| {
            code.put(&[0x48, 0x8B, 0x44, 0x24, 120, 0x48, 0x89, 0x44, 0x24, 48]); // mov rax, [rsp+120]; mov [rsp+48], rax
            code.put(&[0x48, 0xC7, 0x44, 0x24, 56]); // mov qword [rsp+56], size
            code.put(&size.to_le_bytes());
            code.put(&[0xC7, 0x44, 0x24, 64, flags, 0, 0, 0]); // mov dword [rsp+64], flags
            code.put(&[0x48, 0x8D, 0x7C, 0x24, 48, 0x31, 0xF6]); // lea rdi, [rsp+48]; xor esi, esi
            code.call(Function::Sigaltstack);
            code.shown_with_errno();
        };
        let handler = routine(self, |body| {
            given(body);
            // where the frame lies: from the start of the region that uc_stack names to RSP,
            // the siginfo, the context and the machine context, and the size of the region
            body.put(&[0x48, 0x89, 0xE6, 0x49, 0x2B, 0x75, 0x08, 0x4C, 0x89, 0xE2, 0x49, 0x2B, 0x55, 0x08]); // mov rsi, rsp; sub rsi, [r13+8]; mov rdx, r12; sub rdx, [r13+8]
            body.put(&[0x4C, 0x89, 0xE9, 0x49, 0x2B, 0x4D, 0x08, 0x4D, 0x8B, 0x45, 0x30, 0x4D, 0x2B, 0x45, 0x08]); // mov rcx, r13; sub rcx, [r13+8]; mov r8, [r13+48]; sub r8, [r13+8]
            body.show(b"y%lx,%lx,%lx,%lx;");
            body.put(&[0x48, 0x81, 0xEC, 0x80, 0, 0, 0]); // sub rsp, 128
            body.put(&[0x41, 0x8B, 0x75, 0x00, 0x41, 0x8B, 0x55, 0x18, 0x49, 0x8B, 0x4D, 0x10]); // mov esi, [r13]; mov edx, [r13+24]; mov rcx, [r13+16]
            body.show(b"u%d,%d,%lx;");
            // whether RSP lies in the region that uc_stack names
            body.put(&[0x48, 0x89, 0xE0, 0x49, 0x2B, 0x45, 0x08, 0x31, 0xF6]); // mov rax, rsp; sub rax, [r13+8]; xor esi, esi
            body.put(&[0x49, 0x3B, 0x45, 0x10, 0x40, 0x0F, 0x92, 0xC6]); // cmp rax, [r13+16]; setb sil
            body.show(b"in%d;");
            query(body, 16);
            // where the region that uc_stack names begins: from the one that was set, or, when
            // the handler runs on the stack that was interrupted, from the RSP that was
            if disabled {
                body.put(&[0x49, 0x8B, 0x45, 0x30, 0x49, 0x8B, 0x75, 0x08, 0x48, 0x2B, 0x70, 0x48]); // mov rax, [r13+48]; mov rsi, [r13+8]; sub rsi, [rax+72]
            } else {
                body.put(&[0x49, 0x8B, 0x75, 0x08, 0x48, 0x2B, 0x74, 0x24, 0x10]); // mov rsi, [r13+8]; sub rsi, [rsp+16]
            }
            body.show(b"w%lx;");
            // sigaltstack of a new one while on it
            body.put(&[0x49, 0x8B, 0x45, 0x08, 0x48, 0x89, 0x04, 0x24]); // mov rax, [r13+8]; mov [rsp], rax
            body.put(&[0x48, 0xC7, 0x44, 0x24, 0x08, 0, 0, 0x01, 0, 0xC7, 0x44, 0x24, 0x10, 0, 0, 0, 0]); // size 0x10000, flags 0
            body.put(&[0x48, 0x89, 0xE7, 0x31, 0xF6]); // mov rdi, rsp; xor esi, esi
            body.call(Function::Sigaltstack);
            body.shown_with_errno();
            body.put(&[0x48, 0x81, 0xC4, 0x80, 0, 0, 0]); // add rsp, 128
            body.put(&GIVEN_END);
        });
        // mmap(NULL, 0x20000, READ | WRITE, ANON | PRIVATE, -1, 0)
        self.put(&[0x31, 0xFF, 0xBE, 0, 0, 0x02, 0, 0xBA, 3, 0, 0, 0, 0xB9, 0x02, 0x10, 0, 0]);
        self.put(&[0x41, 0xB8, 0xFF, 0xFF, 0xFF, 0xFF, 0x45, 0x31, 0xC9]);
        self.call(Function::Mmap);
        self.put(&[0x48, 0x89, 0x44, 0x24, 120]); // mov [rsp+120], rax
        self.action(handler, Handled { mask: 0, flags: 0x41 });
        self.set(30);
        if disabled {
            set(self, 0x10000, 0);
            set(self, 0, 4);
            query(self, 80);
            set(self, 0x10000, 4);
            query(self, 80);
            self.raise_shown(30);
        } else {
            query(self, 80);
            set(self, 0x7FFF, 0);
            set(self, 0x10000, 2);
            set(self, 0x10000, 0);
            query(self, 80);
            self.raise_shown(30);
            query(self, 80);
        }
    }
}
