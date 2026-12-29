//! `aarch64.sub_ext`：SUB (extended register)，`sub <Rd>, <Rn>, <Rm>{, <extend> {#n}}`。
//!
//! 编码与共用实现见 `addsub_ext.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::addsub_ext::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::ExtRange;

/// SUB (extended register)
#[mlir::op(
    "aarch64.sub_ext",
    format = "$rn `,` $rm ` ` `[` `option` `=` $option `,` `amount` `=` $amount `]` attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    traits(NoMemoryEffect, ExtRange(option, amount))
)]
#[derive(PartialEq)]
pub struct SubExt {
    /// 操作数 Rn（编号 31 为 SP）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器），先扩展再左移；位宽由 `option` 定
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 扩展方式：0..=7 依次 uxtb/uxth/uxtw/uxtx/sxtb/sxth/sxtw/sxtx
    pub option: u8,
    /// 扩展后左移位数 0..=4
    pub amount: u8,
}

const FORM: Form = Form {
    op: "aarch64.sub_ext",
    mnemonic: "sub",
    sub: true,
    flags: false,
};

impl From<Fields> for SubExt {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            rd: f.rd,
            option: f.option,
            amount: f.amount,
            ..Self::default()
        }
    }
}

impl SubExt {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rd: self.rd,
            option: self.option,
            amount: self.amount,
        }
    }
}

impl<'a> AsmParse<'a> for SubExt {
    const MNEMONICS: &'static [&'static str] = &["sub"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SubExt {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SubExt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SubExt {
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
        check_asm_mc::<SubExt>(&[("sub sp, sp, x21", 0xCB35_63FF), ("sub x22, x23, w24, sxth #3", 0xCB38_AEF6)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubExt>(&["sub x0, x1, w2, lsl #2"]);
    }
}