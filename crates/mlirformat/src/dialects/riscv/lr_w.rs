//! `riscv.lr_w`：LR.W：保留取字，`lr.w rd, (rs1)`。
//!
//! 编码与共用实现见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::amo::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// LR.W：保留取字（32 位）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LrW {
    /// 地址 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器（取到的值）
    pub rd: Gpr,
    /// 获取定序（`.aq`）
    pub aq: bool,
    /// 释放定序（`.rl`）
    pub rl: bool,
}

const FORM: Form = Form { op: "riscv.lr_w", mnemonic: "lr.w", funct5: 0x2, double: false, lr: true };

impl From<Fields> for LrW {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, aq: f.aq, rl: f.rl }
    }
}

impl LrW {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, aq: self.aq, rl: self.rl, ..Fields::default() }
    }
}

impl<'a> Op<'a> for LrW {
    const NAME: &str = "lr_w";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for LrW {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for LrW {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for LrW {
    const MNEMONICS: &'static [&'static str] = &["lr.w", "lr.w.aq", "lr.w.rl", "lr.w.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for LrW {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for LrW {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for LrW {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LrW>(&[
            ("lr.w a0, (a1)", 0x1005_A52F),
            ("lr.w.aq a0, (a1)", 0x1405_A52F),
            ("lr.w.rl t0, (sp)", 0x1201_22AF),
            ("lr.w.aqrl zero, (a1)", 0x1605_A02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LrW>(&["lr.w a0, a2, (a1)", "lr.w.x a0, (a1)", "lr.w a0, 0(a1)"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for LrW {}
impl crate::MemAccess for LrW {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.accesses(self.rs1))
    }
}
