//! `aarch64.ands_shift`：ANDS (shifted register)，`ands <Rd>, <Rn>, <Rm>{, <shift> #n}`；别名 `tst`。
//!
//! 编码与共用实现见 `logical_shift.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::logical_shift::{Fields, Form};
use super::reg::{Gpr, Nzcv};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::RotateRange;

/// ANDS (shifted register)
#[mlir::op(
    "aarch64.ands_shift",
    format = "$rn `,` $rm ` ` `[` `shift` `=` $shift `,` `amount` `=` $amount `]` attr-dict `:` type($rn) `,` type($rm) `->` type($rd) `,` type($nzcv)",
    traits(NoMemoryEffect, RotateRange(shift, amount, rd)),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct AndsShift {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器），先移位
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 条件标志结果
    #[dtype]
    pub nzcv: Nzcv,
    /// 移位种类：0 lsl，1 lsr，2 asr，3 ror
    pub shift: u8,
    /// 移位量
    pub amount: u8,
}

const FORM: Form = Form {
    op: "aarch64.ands_shift",
    mnemonic: "ands",
    opc: 3,
    not: false,
};

impl From<Fields> for AndsShift {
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

impl AndsShift {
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

impl<'a> AsmParse<'a> for AndsShift {
    const MNEMONICS: &'static [&'static str] = &["ands", "tst"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AndsShift {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AndsShift {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AndsShift {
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
        check_asm_mc::<AndsShift>(&[("ands x0, x1, x2, lsl #63", 0xEA02_FC20), ("tst x3, x4", 0xEA04_007F), ("tst w5, w6, ror #1", 0x6AC6_04BF)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AndsShift>(&["tst x0, w1"]);
    }
}