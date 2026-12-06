//! `aarch64.scvtf`：SCVTF，`scvtf <Rd>, <Rn>`（有符号整数转浮点）。
//!
//! 编码与共用实现见 `intfp.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::intfp::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SCVTF：有符号整数转浮点
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Scvtf {
    /// 源 Rn（通用寄存器，编号 31 为零寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
    /// 源是 64 位（`x`）
    pub wide: bool,
}

const FORM: Form = Form { op: "aarch64.scvtf", mnemonic: "scvtf", opcode: 2, fmov: false };

impl From<Fields> for Scvtf {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, wide: f.wide }
    }
}

impl Scvtf {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, wide: self.wide }
    }
}

impl<'a> Op<'a> for Scvtf {
    const NAME: &str = "scvtf";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Scvtf {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Scvtf {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Scvtf {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Scvtf {
    const MNEMONICS: &'static [&'static str] = &["scvtf"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Scvtf {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Scvtf {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Scvtf {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Scvtf>(&[
            ("scvtf d0, w1", 0x1E62_0020),
            ("scvtf s0, x1", 0x9E22_0020),
            ("scvtf h0, x30", 0x9EE2_03C0),
            ("scvtf d31, xzr", 0x9E62_03FF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Scvtf>(&["scvtf q0, x1", "scvtf d0, sp", "scvtf d0, d1"]);
    }
}
