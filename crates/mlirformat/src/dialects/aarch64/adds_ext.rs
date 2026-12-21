//! `aarch64.adds_ext`：ADDS (extended register)，`adds <Rd>, <Rn>, <Rm>{, <extend> {#n}}`；别名 `cmn`。
//!
//! 编码与共用实现见 `addsub_ext.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::addsub_ext::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// ADDS (extended register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AddsExt {
    /// 操作数 Rn（编号 31 为 SP）
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器），先扩展再左移；位宽由 `option` 定
    pub rm: ValueId,
    /// 结果 Rd 的寄存器
    pub rd: Gpr,
    /// 扩展方式：0..=7 依次 uxtb/uxth/uxtw/uxtx/sxtb/sxth/sxtw/sxtx
    pub option: u8,
    /// 扩展后左移位数 0..=4
    pub amount: u8,
}

const FORM: Form = Form {
    op: "aarch64.adds_ext",
    mnemonic: "adds",
    sub: false,
    flags: true,
};

impl From<Fields> for AddsExt {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            rd: f.rd,
            option: f.option,
            amount: f.amount,
        }
    }
}

impl AddsExt {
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

impl<'a> Op<'a> for AddsExt {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "adds_ext";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AddsExt {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AddsExt {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AddsExt {
    const MNEMONICS: &'static [&'static str] = &["adds", "cmn"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AddsExt {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AddsExt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AddsExt {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<AddsExt>(&[("adds x17, sp, w18, sxtw", 0xAB32_C3F1), ("cmn x19, w20, uxtb", 0xAB34_027F)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AddsExt>(&["adds sp, x1, w2, uxtb"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for AddsExt {}
impl crate::MemAccess for AddsExt {}
