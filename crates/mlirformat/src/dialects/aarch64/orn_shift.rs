//! `aarch64.orn_shift`：ORN (shifted register)，`orn <Rd>, <Rn>, <Rm>{, <shift> #n}`；别名 `mvn`。
//!
//! 编码与共用实现见 `logical_shift.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::logical_shift::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::RotateRange;

/// ORN (shifted register)
#[mlir::op(
    "aarch64.orn_shift",
    format = "$rn `,` $rm ` ` `[` `shift` `=` $shift `,` `amount` `=` $amount `]` attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    traits(NoMemoryEffect, RotateRange(shift, amount, rd))
)]
#[derive(PartialEq)]
pub struct OrnShift {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器），先移位
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 移位种类：0 lsl，1 lsr，2 asr，3 ror
    pub shift: u8,
    /// 移位量
    pub amount: u8,
}

const FORM: Form = Form {
    op: "aarch64.orn_shift",
    mnemonic: "orn",
    opc: 1,
    not: true,
};

impl From<Fields> for OrnShift {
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

impl OrnShift {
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

impl<'a> AsmParse<'a> for OrnShift {
    const MNEMONICS: &'static [&'static str] = &["orn", "mvn"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for OrnShift {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for OrnShift {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for OrnShift {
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
        check_asm_mc::<OrnShift>(&[("orn x18, x19, x20", 0xAA34_0272), ("mvn x21, x22", 0xAA36_03F5), ("mvn w23, w24, ror #4", 0x2AF8_13F7)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<OrnShift>(&["mvn x0, w1"]);
    }
}