//! `aarch64.fmov_to_fp`：FMOV，`fmov <Rd>, <Rn>`（通用寄存器按位搬到浮点寄存器）。
//!
//! 编码与共用实现见 `intfp.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::intfp::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FMOV：通用寄存器按位搬到浮点寄存器
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FmovToFp {
    /// 源 Rn（通用寄存器，编号 31 为零寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
    /// 源是 64 位（`x`）
    pub wide: bool,
}

const FORM: Form = Form { op: "aarch64.fmov_to_fp", fmov: true };

impl From<Fields> for FmovToFp {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, wide: f.wide }
    }
}

impl FmovToFp {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, wide: self.wide, ..Fields::default() }
    }
}

impl<'a> Op<'a> for FmovToFp {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "fmov_to_fp";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FmovToFp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FmovToFp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FmovToFp {
    const MNEMONICS: &'static [&'static str] = &["fmov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FmovToFp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FmovToFp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FmovToFp {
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
        check_asm_mc::<FmovToFp>(&[
            ("fmov s0, w1", 0x1E27_0020),
            ("fmov d0, x1", 0x9E67_0020),
            ("fmov h0, w1", 0x1EE7_0020),
            ("fmov h0, x1", 0x9EE7_0020),
            ("fmov d0, xzr", 0x9E67_03E0),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmovToFp>(&["fmov q0, x1", "fmov d0, sp", "fmov d0, d1", "fmov s0, x1", "fmov d0, w1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for FmovToFp {}
impl crate::MemAccess for FmovToFp {}
