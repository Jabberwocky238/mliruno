//! Machine instructions from outside: a plugin's intrinsic kept for the target
//! ([`crate::Intrinsic::machine`] giving [`super::LegalOp::Ext`]) is an instruction of its name,
//! which the backend asks an [`Insts`] to encode. A backend is generic over it (no dynamic
//! dispatch); [`NoInsts`] brings none.
//!
//! The backend reads the operands into registers (a constant one given as its value instead)
//! and writes the results from registers; the plugin writes the instruction words between.

use alloc::vec::Vec;

use crate::ir::Error;

/// An operand of an instruction a plugin brings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operand {
    /// The register it was read into, by number (`x5` is 5).
    Reg(u8),
    /// A constant, its value (sign extended).
    Imm(i64),
}

/// The instruction words a plugin writes, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words(pub(crate) Vec<u32>);

impl Words {
    /// Appends a 32-bit instruction word.
    pub fn push(&mut self, word: u32) {
        self.0.push(word);
    }
}

/// The instructions a plugin brings to the targets, by name.
pub trait Insts {
    /// The RV32 words of instruction `name` on `ops`, its results to be in the registers
    /// `results`; `None` when it is not one of these.
    fn riscv32(&self, _name: &str, _ops: &[Operand], _results: &[u8], _out: &mut Words) -> Option<Result<(), Error>> {
        None
    }
}

/// No instructions from outside.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoInsts;

impl Insts for NoInsts {}

impl<T: Insts> Insts for &T {
    fn riscv32(&self, name: &str, ops: &[Operand], results: &[u8], out: &mut Words) -> Option<Result<(), Error>> {
        (**self).riscv32(name, ops, results, out)
    }
}
