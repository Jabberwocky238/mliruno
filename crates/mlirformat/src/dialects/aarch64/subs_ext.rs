//! `aarch64.subs_ext`：SUBS (extended register)，`subs <Rd>, <Rn>, <Rm>{, <extend> {#n}}`；别名 `cmp`。
//!
//! 编码与共用实现见 `addsub_ext.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::addsub_ext::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// SUBS (extended register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubsExt {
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
    op: "aarch64.subs_ext",
    mnemonic: "subs",
    sub: true,
    flags: true,
};

impl From<Fields> for SubsExt {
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

impl SubsExt {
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

impl<'a> Op<'a> for SubsExt {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "subs_ext";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SubsExt {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SubsExt {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SubsExt {
    const MNEMONICS: &'static [&'static str] = &["subs", "cmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SubsExt {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SubsExt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SubsExt {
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
        check_asm_mc::<SubsExt>(&[("cmp sp, x25", 0xEB39_63FF), ("subs x26, sp, x27, lsl #2", 0xEB3B_6BFA), ("cmp sp, w1, uxtw", 0xEB21_43FF)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubsExt>(&["subs sp, sp, x1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for SubsExt {}
impl crate::MemAccess for SubsExt {}
