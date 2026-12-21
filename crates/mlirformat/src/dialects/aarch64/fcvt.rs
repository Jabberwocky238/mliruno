//! `aarch64.fcvt`：FCVT，浮点精度转换，`fcvt <Rd>, <Rn>`（h / s / d 之间）。
//!
//! 编码与共用实现见 `fp1src.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::fp1src::{Fields, Form};
use super::reg::Fpr;
use super::reg::FpSize;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVT：浮点精度转换
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fcvt {
    /// 源 Rn
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
    /// 源的宽度（与结果不同）
    pub from: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcvt", mnemonic: "fcvt", opcode: 0b000100, convert: true, frint: false };

impl From<Fields> for Fcvt {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, from: f.from }
    }
}

impl Fcvt {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, from: self.from, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Fcvt {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "fcvt";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fcvt {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fcvt {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fcvt {
    const MNEMONICS: &'static [&'static str] = &["fcvt"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcvt {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcvt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcvt {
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
        check_asm_mc::<Fcvt>(&[
            ("fcvt d0, s1", 0x1E22_C020),
            ("fcvt s0, d1", 0x1E62_4020),
            ("fcvt h0, d1", 0x1E63_C020),
            ("fcvt d0, h1", 0x1EE2_C020),
            ("fcvt s0, h1", 0x1EE2_4020),
            ("fcvt h0, s1", 0x1E23_C020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcvt>(&["fcvt d0, d1", "fcvt q0, s1", "fcvt s0, b1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Fcvt {}
impl crate::MemAccess for Fcvt {}
