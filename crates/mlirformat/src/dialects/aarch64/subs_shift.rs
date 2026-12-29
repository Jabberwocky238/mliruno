//! `aarch64.subs_shift`：SUBS (shifted register)，`subs <Rd>, <Rn>, <Rm>{, <shift> #n}`；别名 `cmp`、`negs`。
//!
//! 编码与共用实现见 `addsub_shift.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::addsub_shift::{Fields, Form};
use super::reg::{Gpr, Nzcv};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::ShiftRange;

/// SUBS (shifted register)
#[mlir::op(
    "aarch64.subs_shift",
    format = "$rn `,` $rm ` ` `[` `shift` `=` $shift `,` `amount` `=` $amount `]` attr-dict `:` type($rn) `,` type($rm) `->` type($rd) `,` type($nzcv)",
    traits(NoMemoryEffect, ShiftRange(shift, amount, rd)),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct SubsShift {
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
    /// 移位种类：0 lsl，1 lsr，2 asr
    pub shift: u8,
    /// 移位量
    pub amount: u8,
}

const FORM: Form = Form {
    op: "aarch64.subs_shift",
    mnemonic: "subs",
    sub: true,
    flags: true,
};

impl From<Fields> for SubsShift {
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

impl SubsShift {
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

impl<'a> AsmParse<'a> for SubsShift {
    const MNEMONICS: &'static [&'static str] = &["subs", "cmp", "negs"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SubsShift {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SubsShift {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SubsShift {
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
        check_asm_mc::<SubsShift>(&[("negs x14, x15, lsl #2", 0xEB0F_0BEE), ("cmp x16, x17", 0xEB11_021F), ("cmp xzr, x20", 0xEB14_03FF)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubsShift>(&["cmp sp, x1", "subs x0, x1, x2, ror #3"]);
    }
}