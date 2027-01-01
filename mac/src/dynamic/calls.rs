//! Cases that are a list of calls of libSystem and what each of them gives: the arguments, what
//! is printed of the answer, and the output that the specification says.

use super::{Code, Function};

/// An argument of a call.
#[derive(Clone, Copy, Debug)]
pub(super) enum Arg {
    Int(i64),
    Text(&'static str),
    /// the address of the scratch area, so far into it
    Scratch(u8),
    /// what an earlier call gave, kept in this place
    Kept(u8),
    /// so far past what an earlier call gave
    Past(u8, u8),
}

/// What is done with the answer.
#[derive(Clone, Copy, Debug)]
pub(super) enum Show {
    /// print it, and errno when it is -1
    Value,
    /// print whether it is -1, and errno when it is; keep it in this place
    Keep(u8),
}

/// One thing that a case of calls does.
#[derive(Clone, Copy, Debug)]
pub(super) enum Action {
    Call(Function, &'static [Arg], Show),
    /// store the byte at the kept address
    Poke(u8, u8),
    /// print the byte at the kept address
    Peek(u8),
    /// print errno
    Errno,
    /// print the `int` this far into the scratch area
    Word(u8),
    /// print the byte this far into the scratch area
    Byte(u8),
    /// print the string this far into the scratch area
    Text(u8),
    /// print by how much the `int` this far into the scratch area exceeds what is kept in a place
    Excess(u8, u8),
    /// store a word this far into the scratch area
    Store(u8, i64),
    /// print the `int` at the kept address
    Int(u8),
    /// print whether the word at the kept address is what `main` was given: 12 for argc, 13 for
    /// argv, 14 for envp
    Given(u8, u8),
    /// print whether RSP is below the first kept address and no further from it than the second
    Within(u8, u8),
}

/// The places of the results, then the scratch area.
const KEPT: u8 = 8;
const AREA: u32 = 0x200;

/// How far from RSP the scratch area's byte `at` lies.
fn scratch(at: u8) -> [u8; 4] {
    u32::from(KEPT).saturating_mul(8).saturating_add(u32::from(at)).to_le_bytes()
}

/// mov register, argument (rdi, rsi, rdx, rcx, r8, r9 in this order)
fn load(code: &mut Code, number: usize, argument: Arg) {
    // (REX.W and the register of `mov r64, imm64`; lea and mov from [rsp] use the same numbers)
    const REGISTERS: [(u8, u8); 6] = [(0x48, 7), (0x48, 6), (0x48, 2), (0x48, 1), (0x4C, 0), (0x4C, 1)];
    let Some(&(rex, register)) = REGISTERS.get(number) else { return };
    match argument {
        Arg::Int(value) => {
            let rex = if rex == 0x4C { 0x49 } else { rex };
            code.put(&[rex, 0xB8 | register]);
            code.put(&value.to_le_bytes());
        }
        Arg::Text(text) => {
            // lea r64, [rip + the text], which lies behind a jump over it
            let [skip, ..] = text.len().saturating_add(1).to_le_bytes();
            code.put(&[rex, 0x8D, 0x05 | register << 3, 2, 0, 0, 0, 0xEB, skip]);
            code.put(text.as_bytes());
            code.put(&[0]);
        }
        Arg::Scratch(at) => {
            // lea r64, [rsp + disp32]
            code.put(&[rex, 0x8D, 0x84 | register << 3, 0x24]);
            code.put(&scratch(at));
        }
        Arg::Kept(place) => {
            // mov r64, [rsp + disp8]
            code.put(&[rex, 0x8B, 0x44 | register << 3, 0x24, place.saturating_mul(8)]);
        }
        Arg::Past(place, by) => {
            // mov r64, [rsp + disp8]; add r64, imm8
            code.put(&[rex, 0x8B, 0x44 | register << 3, 0x24, place.saturating_mul(8)]);
            code.put(&[if rex == 0x4C { 0x49 } else { rex }, 0x83, 0xC0 | register, by]);
        }
    }
}

/// printf of errno
fn errno(code: &mut Code) {
    code.call(Function::Error);
    code.put(&[0x8B, 0x30]); // mov esi, [rax]
    code.show(b"e%d;");
}

impl Code {
    pub(super) fn calls(&mut self, actions: &[Action]) {
        self.put(&[0x48, 0x81, 0xEC]); // sub rsp, AREA
        self.put(&AREA.to_le_bytes());
        for action in actions {
            match *action {
                Action::Call(function, arguments, show) => {
                    for (number, argument) in arguments.iter().enumerate() {
                        load(self, number, *argument);
                    }
                    self.put(&[0x31, 0xC0]); // xor eax, eax (no vector arguments of a variadic call)
                    self.call(function);
                    // (the answer is kept past the calls of printf)
                    self.put(&[0x48, 0x89, 0x44, 0x24, KEPT.saturating_sub(1).saturating_mul(8)]); // mov [rsp + 56], rax
                    match show {
                        Show::Value => {
                            self.put(&[0x48, 0x89, 0xC6]); // mov rsi, rax
                            self.show(b"%ld;");
                        }
                        Show::Keep(place) => {
                            self.put(&[0x48, 0x89, 0x44, 0x24, place.saturating_mul(8)]); // mov [rsp + place], rax
                            self.put(&[0x31, 0xC9, 0x48, 0x83, 0xF8, 0xFF, 0x0F, 0x94, 0xC1, 0x89, 0xCE]); // whether rax is -1
                            self.show(b"%d;");
                        }
                    }
                    // cmp qword [rsp + 56], -1; jne past the errno
                    self.put(&[0x48, 0x83, 0x7C, 0x24, KEPT.saturating_sub(1).saturating_mul(8), 0xFF, 0x0F, 0x85]);
                    let at = self.0.len();
                    self.put(&[0; 4]);
                    errno(self);
                    let past = u32::try_from(self.0.len().saturating_sub(at.saturating_add(4))).unwrap_or(0);
                    for (to, byte) in self.0.iter_mut().skip(at).zip(past.to_le_bytes()) {
                        *to = byte;
                    }
                }
                Action::Poke(place, value) => {
                    self.put(&[0x48, 0x8B, 0x44, 0x24, place.saturating_mul(8), 0xC6, 0x00, value]); // mov rax, [..]; mov byte [rax], value
                }
                Action::Errno => errno(self),
                Action::Word(at) => {
                    self.put(&[0x8B, 0xB4, 0x24]); // mov esi, [rsp + disp32]
                    self.put(&scratch(at));
                    self.show(b"%d;");
                }
                Action::Byte(at) => {
                    self.put(&[0x0F, 0xB6, 0xB4, 0x24]); // movzx esi, byte [rsp + disp32]
                    self.put(&scratch(at));
                    self.show(b"%d;");
                }
                Action::Excess(at, place) => {
                    self.put(&[0x8B, 0xB4, 0x24]); // mov esi, [rsp + disp32]
                    self.put(&scratch(at));
                    self.put(&[0x2B, 0x74, 0x24, place.saturating_mul(8)]); // sub esi, [rsp + place]
                    self.show(b"%d;");
                }
                Action::Text(at) => {
                    load(self, 1, Arg::Scratch(at));
                    self.show(b"%s;");
                }
                Action::Store(at, value) => {
                    load(self, 0, Arg::Int(value));
                    load(self, 1, Arg::Scratch(at));
                    self.put(&[0x48, 0x89, 0x3E]); // mov [rsi], rdi
                }
                Action::Int(place) => {
                    self.put(&[0x48, 0x8B, 0x44, 0x24, place.saturating_mul(8), 0x8B, 0x30]); // mov rax, [..]; mov esi, [rax]
                    self.show(b"%d;");
                }
                Action::Given(place, register) => {
                    // mov rax, [..]; xor ecx, ecx; cmp [rax], r12..r14; sete cl; mov esi, ecx
                    self.put(&[0x48, 0x8B, 0x44, 0x24, place.saturating_mul(8), 0x31, 0xC9, 0x4C, 0x39, 0x20 | (register.saturating_sub(8)) << 3, 0x0F, 0x94, 0xC1, 0x89, 0xCE]);
                    self.show(b"%d;");
                }
                Action::Within(top, size) => {
                    // mov rax, [top]; sub rax, rsp; xor ecx, ecx; cmp rax, [size]; setbe cl; mov esi, ecx
                    self.put(&[0x48, 0x8B, 0x44, 0x24, top.saturating_mul(8), 0x48, 0x29, 0xE0, 0x31, 0xC9]);
                    self.put(&[0x48, 0x3B, 0x44, 0x24, size.saturating_mul(8), 0x0F, 0x96, 0xC1, 0x89, 0xCE]);
                    self.show(b"%d;");
                }
                Action::Peek(place) => {
                    self.put(&[0x48, 0x8B, 0x44, 0x24, place.saturating_mul(8), 0x0F, 0xB6, 0x30]); // mov rax, [..]; movzx esi, byte [rax]
                    self.show(b"%d;");
                }
            }
        }
        self.put(&[0x48, 0x81, 0xC4]); // add rsp, AREA
        self.put(&AREA.to_le_bytes());
    }
}
