//! `aarch64.fadd`：FADD，`fadd <Rd>, <Rn>, <Rm>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp2src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp2src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FADD：浮点加
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fadd {
    /// 源 Rn
    pub rn: ValueId,
    /// 源 Rm
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.fadd", mnemonic: "fadd", opcode: 2 };

impl From<Fields> for Fadd {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, rd: f.rd }
    }
}

impl Fadd {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, rd: self.rd }
    }
}

impl<'a> Op<'a> for Fadd {
    const NAME: &str = "fadd";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fadd {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fadd {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fadd {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fadd {
    const MNEMONICS: &'static [&'static str] = &["fadd"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fadd {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fadd {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fadd {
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
        check_asm_mc::<Fadd>(&[
            ("fadd s0, s1, s2", 0x1E22_2820),
            ("fadd d3, d4, d5", 0x1E65_2883),
            ("fadd h0, h1, h2", 0x1EE2_2820),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fadd>(&["fadd s0, s1, d2", "fadd b0, b1, b2", "fadd q0, q1, q2", "fadd x0, x1, x2"]);
    }
}
