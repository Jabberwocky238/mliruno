//! MIPS encoding (MIPS32 and MIPS64 alike), as `MipsMCCodeEmitter` writes an instruction: its
//! fixed bits and each operand's value (`EncoderMethod`) placed where `Inst` says. Little-endian.

use alloc::vec::Vec;

use super::isel::{Class, Encoder, Encoding, Opcode, Reg};

/// An instruction operand, in the instruction's order (outs, then ins): a register, an immediate
/// (a branch's: the distance in bytes from the branch), a memory reference (base, offset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum A {
    R(Reg),
    I(i64),
    M(Reg, i64),
}

#[derive(Default)]
pub struct Asm {
    pub bytes: Vec<u8>,
}

impl Reg {
    pub fn code(self) -> u32 {
        Reg::ENCODINGS[self as usize].into()
    }

    /// The register of `class` that `code` names (`$8` is `T0` or `T0_64`, `$f0` `F0` or `D0`).
    pub fn of(class: Class, code: u32) -> Reg {
        Class::MEMBERS[class as usize].iter().copied().find(|r| r.code() == code).unwrap_or_else(|| panic!("{class:?} has no register {code}"))
    }
}

impl Opcode {
    pub fn desc<'t>(self) -> &'t super::isel::Desc<'t> {
        &Opcode::DESCS[self as usize]
    }

    pub fn name<'t>(self) -> &'t str {
        Opcode::NAMES[self as usize]
    }

    /// The instruction word; panics on a pseudo instruction or operands that do not fit it.
    fn word(self, ops: &[A]) -> u32 {
        let desc = self.desc();
        let e: Encoding = desc.encoding.unwrap_or_else(|| panic!("{} is a pseudo instruction", self.name()));
        assert_eq!(ops.len(), desc.operands.len(), "{}: operands", self.name());
        let mut w = e.bits;
        for f in e.fields {
            let v = desc.operands[usize::from(f.operand)].encoder.value(ops[usize::from(f.operand)]);
            let mask = if f.width >= 32 { u32::MAX } else { (1u32 << f.width) - 1 };
            w |= ((v >> f.from) & mask) << f.at;
        }
        w
    }
}

impl Encoder {
    /// `getMemEncoding`: the base register over the 16-bit offset; `getBranchTargetOpValue`: the
    /// distance in words from the delay slot; `getJumpTargetOpValue`: the target's word address.
    fn value(self, a: A) -> u32 {
        match (self, a) {
            (_, A::R(r)) => r.code(),
            (_, A::M(base, off)) => base.code() << 16 | (off as u32 & 0xffff),
            (Encoder::GetBranchTargetOpValue, A::I(v)) => ((v - 4) >> 2) as u32,
            (Encoder::GetJumpTargetOpValue, A::I(v)) => (v >> 2) as u32,
            (_, A::I(v)) => v as u32,
        }
    }
}

impl Asm {
    pub fn here(&self) -> usize {
        self.bytes.len()
    }

    /// Encodes `op`, returning where it is.
    pub fn inst(&mut self, op: Opcode, ops: &[A]) -> usize {
        let at = self.here();
        self.bytes.extend_from_slice(&op.word(ops).to_le_bytes());
        at
    }

    /// Encodes `op` again over the instruction at `at`.
    pub fn put(&mut self, at: usize, op: Opcode, ops: &[A]) {
        self.bytes[at..at + 4].copy_from_slice(&op.word(ops).to_le_bytes());
    }

    /// A word given as it is (an instruction the tables do not have: `sync`, `rdhwr`).
    pub fn word(&mut self, w: u32) {
        self.bytes.extend_from_slice(&w.to_le_bytes());
    }

    /// `nop` (`sll $zero, $zero, 0`), the delay slot after a branch or jump.
    pub fn nop(&mut self) {
        self.bytes.extend_from_slice(&0u32.to_le_bytes());
    }
}
