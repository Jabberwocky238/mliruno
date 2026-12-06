//! `aarch64.fmin`：FMIN，`fmin <Rd>, <Rn>, <Rm>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp2src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp2src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FMIN：浮点取小
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fmin {
    /// 源 Rn
    pub rn: ValueId,
    /// 源 Rm
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.fmin", mnemonic: "fmin", opcode: 5 };

impl From<Fields> for Fmin {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, rd: f.rd }
    }
}

impl Fmin {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, rd: self.rd }
    }
}

impl<'a> Op<'a> for Fmin {
    const NAME: &str = "fmin";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fmin {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fmin {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fmin {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fmin {
    const MNEMONICS: &'static [&'static str] = &["fmin"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fmin {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fmin {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fmin {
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
        check_asm_mc::<Fmin>(&[
            ("fmin d0, d1, d2", 0x1E62_5820),
            ("fmin h0, h1, h2", 0x1EE2_5820),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fmin>(&["fmin s0, s1, d2", "fmin b0, b1, b2", "fmin q0, q1, q2", "fmin x0, x1, x2"]);
    }
}
