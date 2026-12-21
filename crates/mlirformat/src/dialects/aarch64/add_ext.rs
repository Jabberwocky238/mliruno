//! `aarch64.add_ext`：ADD (extended register)，`add <Rd>, <Rn>, <Rm>{, <extend> {#n}}`。
//!
//! 编码与共用实现见 `addsub_ext.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::addsub_ext::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// ADD (extended register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AddExt {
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
    op: "aarch64.add_ext",
    mnemonic: "add",
    sub: false,
    flags: false,
};

impl From<Fields> for AddExt {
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

impl AddExt {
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

impl<'a> Op<'a> for AddExt {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "add_ext";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AddExt {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AddExt {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AddExt {
    const MNEMONICS: &'static [&'static str] = &["add"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AddExt {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AddExt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AddExt {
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
        check_asm_mc::<AddExt>(&[
            ("add sp, x1, x2", 0x8B22_603F),
            ("add x0, sp, w1, uxtw #2", 0x8B21_4BE0),
            ("add x3, x4, w5, sxtb", 0x8B25_8083),
            ("add x6, x7, x8, sxtx #4", 0x8B28_F0E6),
            ("add x9, sp, x10", 0x8B2A_63E9),
            ("add sp, sp, x11, lsl #3", 0x8B2B_6FFF),
            ("add w12, wsp, w13", 0x0B2D_43EC),
            ("add w14, w15, w16, uxth #1", 0x0B30_25EE),
            ("add x0, x1, x2, uxtx", 0x8B22_6020),
            ("add w0, w1, w2, uxtw", 0x0B22_4020),
            ("add wsp, w1, w2", 0x0B22_403F),
            ("add x0, x1, w2, uxtw", 0x8B22_4020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AddExt>(&[
            "add x0, x1, w2",
            "add x0, x1, x2, lsl #1",
            "add x0, sp, w1, uxtw #5",
            "add x0, sp, x1, uxtw",
            "add x0, sp, w1, sxtx",
            "add x0, xzr, w1, uxtb",
        ]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for AddExt {}
impl crate::MemAccess for AddExt {}
