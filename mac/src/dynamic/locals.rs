//! The cases of thread-local variables: the `__DATA` segment they live in, the code of their
//! `main`, and what macOS prints for it.

use super::{BASE, Code, Function, Run, Section, longs, segment, threading};

/// Where `__DATA` is in the file of a case that has thread-local variables.
pub(super) const DATA: u64 = 0x2000;
/// The descriptors are first, then the initial values of the variables, then the zeroed ones.
const DESCRIPTOR: u64 = 24;
const INITIAL: u64 = 0x50;
const ZEROED: u64 = 0x60;
/// Where each variable lies in a thread's block: two with an initial value and one without.
const OFFSETS: [u64; 3] = [0, 8, 16];

/// What a case of thread-local variables does.
#[derive(Clone, Copy, Debug)]
pub(super) enum Locals {
    /// read the three variables, write two of them, read again, and print how far apart they are
    Values,
    /// main writes a variable, then a thread reads and writes its own
    Threads,
    /// the registers that a call of the thunk keeps, for the first call of a thread and a later one
    Registers,
    /// the functions of `_tlv_atexit` and of `atexit` when `main` returns
    Atexit,
    /// a function of `_tlv_atexit` that registers another and reads a variable
    Again,
    /// the functions and then a key's destructor when a thread ends, and then when `main` returns
    ThreadEnd,
    /// a thread calls `exit` while main waits for it
    ThreadExit,
    /// `_exit` with a function registered
    Quit,
    /// read a variable of a file whose header does not say that it has thread-local variables
    Unflagged,
}

/// The bytes of `__DATA`: three descriptors `{thunk, key, offset}`, then two initial values.
/// The thunks are written by the chain of the fixups.
pub(super) fn bytes(import: u64) -> Vec<u8> {
    let mut out = Vec::new();
    for (number, offset) in (1_u64..).zip(OFFSETS) {
        // (a bind; the next pointer is 6 words of 4 bytes further, and there is none after the last)
        let next = if number == 3 { 0 } else { 6 << 51 };
        longs(&mut out, &[1 << 63 | next | import, 0, offset]);
    }
    out.resize(usize::try_from(INITIAL).unwrap_or(0), 0);
    longs(&mut out, &[11, 22]);
    out
}

pub(super) fn segment_of() -> Vec<u8> {
    let sections = [
        Section { name: "__thread_vars", at: DATA, size: DESCRIPTOR.saturating_mul(3), flags: 0x13 },
        Section { name: "__thread_data", at: DATA.saturating_add(INITIAL), size: 16, flags: 0x11 },
        Section { name: "__thread_bss", at: DATA.saturating_add(ZEROED), size: 16, flags: 0x12 },
    ];
    segment("__DATA", [BASE.saturating_add(DATA), 0x1000, DATA, 0x1000], 3, 0, &sections)
}

/// lea of the register (0x3D rdi, 0x05 rax), [the descriptor of a variable]
fn descriptor(code: &mut Code, register: u8, variable: u64) {
    threading::address(code, register, usize::try_from(DATA.saturating_add(variable.saturating_mul(DESCRIPTOR)).saturating_sub(super::CODE)).unwrap_or(0));
}

/// rax = the address of the variable in this thread
fn local(code: &mut Code, variable: u64) {
    descriptor(code, 0x3D, variable);
    code.put(&[0xFF, 0x17]); // call [rdi]
}

/// printf of the variable
fn read(code: &mut Code, variable: u64) {
    local(code, variable);
    code.put(&[0x48, 0x8B, 0x30]); // mov rsi, [rax]
    code.show(b"%ld;");
}

fn write(code: &mut Code, variable: u64, value: u8) {
    local(code, variable);
    code.put(&[0x48, 0xC7, 0x00, value, 0, 0, 0]); // mov qword [rax], value
}

/// a function that prints what it is given
fn printer(code: &mut Code) -> usize {
    threading::routine(code, threading::printing)
}

/// `_tlv_atexit(function, argument)`
fn later(code: &mut Code, function: usize, argument: u8) {
    threading::address(code, 0x3D, function);
    code.put(&[0xBE, argument, 0, 0, 0]); // mov esi, argument
    code.call(Function::TlvAtexit);
}

/// `atexit` of a function that prints `x;`
fn at_exit(code: &mut Code) {
    let function = threading::routine(code, |body| {
        body.put(&[0x48, 0x83, 0xEC, 0x08]); // sub rsp, 8
        body.show(b"x;");
        body.put(&[0x48, 0x83, 0xC4, 0x08, 0xC3]); // add rsp, 8; ret
    });
    threading::address(code, 0x3D, function);
    code.call(Function::Atexit);
}

/// Calls the thunk with a value of its own in every register that a C function may change, and
/// prints which of them came back changed: the bits are rsi, rdx, rcx, r8, r9, r10, r11, rdi,
/// xmm0, xmm7 and xmm15.
fn registers(code: &mut Code) {
    // (the address of the block is not asked for: only the registers)
    code.put(&[0x48, 0x83, 0xEC, 0x10, 0x48, 0xC7, 0x04, 0x24, 0, 0, 0, 0]); // sub rsp, 16; mov qword [rsp], 0
    let general: [(u8, u8, u8); 7] = [(0x48, 0xBE, 0xC6), (0x48, 0xBA, 0xC2), (0x48, 0xB9, 0xC1), (0x49, 0xB8, 0xC0), (0x49, 0xB9, 0xC1), (0x49, 0xBA, 0xC2), (0x49, 0xBB, 0xC3)];
    let value = |number: u64| 0x0101_0101_0101_0101_u64.wrapping_mul(number.saturating_add(1));
    // movq xmm, rax and back
    let vectors: [([u8; 5], [u8; 5]); 3] = [([0x66, 0x48, 0x0F, 0x6E, 0xC0], [0x66, 0x48, 0x0F, 0x7E, 0xC0]), ([0x66, 0x48, 0x0F, 0x6E, 0xF8], [0x66, 0x48, 0x0F, 0x7E, 0xF8]), ([0x66, 0x4C, 0x0F, 0x6E, 0xF8], [0x66, 0x4C, 0x0F, 0x7E, 0xF8])];
    for (number, (to, _)) in (8_u64..).zip(vectors) {
        code.put(&[0x48, 0xB8]); // mov rax, value
        code.put(&value(number).to_le_bytes());
        code.put(&to);
    }
    for (number, (prefix, opcode, _)) in (0_u64..).zip(general) {
        code.put(&[prefix, opcode]); // mov register, value
        code.put(&value(number).to_le_bytes());
    }
    descriptor(code, 0x3D, 0);
    code.put(&[0xFF, 0x17]); // call [rdi]
    // or qword [rsp], bit, unless the comparison before found them equal
    let differs = |code: &mut Code, bit: u32| {
        code.put(&[0x74, 0x08, 0x48, 0x81, 0x0C, 0x24]); // je past the or
        code.put(&(1_u32 << bit).to_le_bytes());
    };
    for (number, (prefix, _, reg)) in (0_u64..).zip(general) {
        code.put(&[0x48, 0xB8]); // mov rax, value
        code.put(&value(number).to_le_bytes());
        code.put(&[prefix, 0x39, reg]); // cmp register, rax
        differs(code, u32::try_from(number).unwrap_or(0));
    }
    descriptor(code, 0x05, 0);
    code.put(&[0x48, 0x39, 0xC7]); // cmp rdi, rax
    differs(code, 7);
    for (number, (_, back)) in (8_u64..).zip(vectors) {
        code.put(&back);
        code.put(&[0x48, 0xB9]); // mov rcx, value
        code.put(&value(number).to_le_bytes());
        code.put(&[0x48, 0x39, 0xC8]); // cmp rax, rcx
        differs(code, u32::try_from(number).unwrap_or(0));
    }
    code.put(&[0x48, 0x8B, 0x34, 0x24]); // mov rsi, [rsp]
    code.show(b"%lx;");
    code.put(&[0x48, 0x83, 0xC4, 0x10]); // add rsp, 16
}

impl Code {
    pub(super) fn locals(&mut self, what: Locals) {
        // [rsp]: a thread; [rsp+8]: a value; [rsp+16]: a key; [rsp+56]: what create answered
        self.put(&[0x48, 0x83, 0xEC, 0x40]); // sub rsp, 64
        threading::no_answers(self);
        match what {
            Locals::Unflagged => read(self, 0),
            Locals::Values => {
                for variable in 0..3 {
                    read(self, variable);
                }
                write(self, 0, 100);
                write(self, 2, 5);
                for variable in 0..3 {
                    read(self, variable);
                }
                local(self, 0);
                self.put(&[0x48, 0x89, 0x44, 0x24, 0x08]); // mov [rsp+8], rax
                for variable in [1, 2, 0] {
                    local(self, variable);
                    self.put(&[0x48, 0x2B, 0x44, 0x24, 0x08, 0x48, 0x89, 0xC6]); // sub rax, [rsp+8]; mov rsi, rax
                    self.show(b"%ld;");
                }
            }
            Locals::Threads => {
                let start = threading::routine(self, |body| {
                    body.put(&[0x53, 0x48, 0x89, 0xFB]); // push rbx; mov rbx, rdi
                    read(body, 0);
                    write(body, 0, 9);
                    local(body, 0);
                    body.put(&[0x31, 0xC9, 0x48, 0x39, 0xD8, 0x0F, 0x95, 0xC1, 0x89, 0xCE]); // whether rax is not rbx
                    body.show(b"%d;");
                    read(body, 0);
                    body.put(&[0x31, 0xC0, 0x5B, 0xC3]); // xor eax, eax; pop rbx; ret
                });
                write(self, 0, 100);
                local(self, 0);
                self.put(&[0x48, 0x89, 0xC1]); // mov rcx, rax
                threading::create(self, 0, start, &[]);
                threading::join(self, 0);
                read(self, 0);
            }
            Locals::Registers => {
                registers(self);
                registers(self);
                let start = threading::routine(self, |body| {
                    body.put(&[0x53]); // push rbx
                    registers(body);
                    body.put(&[0x31, 0xC0, 0x5B, 0xC3]); // xor eax, eax; pop rbx; ret
                });
                threading::create(self, 0, start, &[]);
                threading::join(self, 0);
            }
            Locals::Atexit => {
                let function = printer(self);
                later(self, function, 1);
                at_exit(self);
                later(self, function, 2);
                self.show(b"main;");
            }
            Locals::Again => {
                let function = printer(self);
                let again = threading::routine(self, |body| {
                    body.put(&[0x48, 0x83, 0xEC, 0x08]); // sub rsp, 8
                    read(body, 0);
                    later(body, function, 7);
                    body.put(&[0x48, 0x83, 0xC4, 0x08, 0xC3]); // add rsp, 8; ret
                });
                write(self, 0, 100);
                later(self, function, 1);
                later(self, again, 0);
            }
            Locals::ThreadEnd => {
                let function = printer(self);
                threading::key(self, 16, function);
                let start = threading::routine(self, |body| {
                    body.put(&[0x53, 0x48, 0x89, 0xFB]); // push rbx; mov rbx, rdi (the key's place)
                    later(body, function, 1);
                    body.put(&[0x48, 0x8B, 0x3B, 0xBE, 5, 0, 0, 0]); // mov rdi, [rbx]; mov esi, 5
                    body.call(Function::SetSpecific);
                    later(body, function, 2);
                    body.put(&[0x31, 0xC0, 0x5B, 0xC3]); // xor eax, eax; pop rbx; ret
                });
                self.put(&[0x48, 0x8D, 0x4C, 0x24, 0x10]); // lea rcx, [rsp+16]
                threading::create(self, 0, start, &[]);
                threading::join(self, 0);
                later(self, function, 3);
            }
            Locals::ThreadExit => {
                let function = printer(self);
                let start = threading::routine(self, |body| {
                    body.put(&[0x53]); // push rbx
                    later(body, function, 2);
                    body.put(&[0xBF, 7, 0, 0, 0]); // mov edi, 7
                    body.call(Function::Exit);
                });
                later(self, function, 1);
                at_exit(self);
                threading::create(self, 0, start, &[]);
                threading::join(self, 0);
            }
            Locals::Quit => {
                let function = printer(self);
                later(self, function, 1);
                self.show(b"main;");
                self.put(&[0xBF, 3, 0, 0, 0]); // mov edi, 3
                self.call(Function::ExitNow);
            }
        }
        self.put(&[0x48, 0x83, 0xC4, 0x40]); // add rsp, 64
    }

}

impl Run {
    pub(super) fn localized(&mut self, what: Locals) -> Option<String> {
        match what {
            // (dyld leaves the thunks of such a file as they were linked, and that one aborts)
            Locals::Unflagged => return Some("signal 6".to_owned()),
            Locals::Values => self.printed("11;22;0;100;22;5;8;16;0;"),
            Locals::Threads => self.printed("11;1;9;0;0;0;100;"),
            Locals::Registers => self.printed("0;0;0;0;0;0;"),
            // (the functions of `_tlv_atexit` run first, the last one first, then `atexit`'s)
            Locals::Atexit => self.printed("main;d2;d1;x;"),
            Locals::Again => self.printed("100;d7;d1;"),
            Locals::ThreadEnd => self.printed("0;d2;d1;d5;0;0;0;d3;"),
            Locals::ThreadExit => {
                self.printed("d2;x;");
                return Some(self.exit(7));
            }
            Locals::Quit => {
                self.printed("main;");
                return Some("exit 3".to_owned());
            }
        }
        None
    }
}
