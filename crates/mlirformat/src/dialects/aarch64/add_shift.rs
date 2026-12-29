//! `aarch64.add_shift`：ADD (shifted register)，`add <Rd>, <Rn>, <Rm>{, <shift> #n}`。
//!
//! 编码与共用实现见 `addsub_shift.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::addsub_shift::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::ShiftRange;

/// ADD (shifted register)
#[mlir::op(
    "aarch64.add_shift",
    format = "$rn `,` $rm ` ` `[` `shift` `=` $shift `,` `amount` `=` $amount `]` attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    traits(NoMemoryEffect, ShiftRange(shift, amount, rd))
)]
#[derive(PartialEq)]
pub struct AddShift {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器），先移位
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 移位种类：0 lsl，1 lsr，2 asr
    pub shift: u8,
    /// 移位量
    pub amount: u8,
}

const FORM: Form = Form {
    op: "aarch64.add_shift",
    mnemonic: "add",
    sub: false,
    flags: false,
};

impl From<Fields> for AddShift {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            rd: f.rd,
            shift: f.shift,
            amount: f.amount,
            ..Self::default()
        }
    }
}

impl AddShift {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rd: self.rd,
            shift: self.shift,
            amount: self.amount,
        }
    }
}

impl<'a> AsmParse<'a> for AddShift {
    const MNEMONICS: &'static [&'static str] = &["add"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AddShift {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AddShift {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AddShift {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<AddShift>(&[("add x0, x1, x2", 0x8B02_0020), ("add w3, w4, w5, lsl #31", 0x0B05_7C83), ("add x0, xzr, x1", 0x8B01_03E0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AddShift>(&["add x0, x1, x2, ror #1", "add w0, w1, w2, lsl #32", "add x0, x1, w2", "add sp, x1, x2"]);
    }
}