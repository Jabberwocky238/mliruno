//! `aarch64.cvtf`：SCVTF / UCVTF，整数转浮点，`scvtf|ucvtf <Rd>, <Rn>`；有无符号是参数。
//!
//! 编码与共用实现见 `intfp.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::intfp::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SCVTF / UCVTF：整数转浮点
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cvtf {
    /// 源 Rn（通用寄存器，编号 31 为零寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
    /// 源是 64 位（`x`）
    pub wide: bool,
    /// 源是有符号整数
    pub signed: bool,
}

const FORM: Form = Form { op: "aarch64.cvtf", fmov: false };

impl From<Fields> for Cvtf {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, wide: f.wide, signed: f.signed }
    }
}

impl Cvtf {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, wide: self.wide, signed: self.signed }
    }
}

impl<'a> Op<'a> for Cvtf {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "cvtf";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Cvtf {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Cvtf {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Cvtf {
    const MNEMONICS: &'static [&'static str] = &["scvtf", "ucvtf"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Cvtf {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Cvtf {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0), FORM.pattern(1)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Cvtf {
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
        check_asm_mc::<Cvtf>(&[
            ("scvtf d0, w1", 0x1E62_0020),
            ("scvtf s0, x1", 0x9E22_0020),
            ("scvtf h0, x30", 0x9EE2_03C0),
            ("scvtf d31, xzr", 0x9E62_03FF),
            ("ucvtf d0, x1", 0x9E63_0020),
            ("ucvtf h0, w1", 0x1EE3_0020),
            ("ucvtf s5, w6", 0x1E23_00C5),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Cvtf>(&["scvtf q0, x1", "ucvtf d0, sp", "scvtf d0, d1", "cvtf d0, x1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Cvtf {}
impl crate::MemAccess for Cvtf {}
