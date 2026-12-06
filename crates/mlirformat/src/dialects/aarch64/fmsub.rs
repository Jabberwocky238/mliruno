//! `aarch64.fmsub`：FMSUB，`fmsub <Rd>, <Rn>, <Rm>, <Ra>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp3src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp3src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FMSUB：浮点乘减 Ra - Rn*Rm
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fmsub {
    /// 源 Rn
    pub rn: ValueId,
    /// 源 Rm
    pub rm: ValueId,
    /// 源 Ra（加数）
    pub ra: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.fmsub", mnemonic: "fmsub", opcode: 1 };

impl From<Fields> for Fmsub {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, ra: f.ra, rd: f.rd }
    }
}

impl Fmsub {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, ra: self.ra, rd: self.rd }
    }
}

impl<'a> Op<'a> for Fmsub {
    const NAME: &str = "fmsub";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fmsub {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fmsub {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fmsub {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fmsub {
    const MNEMONICS: &'static [&'static str] = &["fmsub"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fmsub {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fmsub {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fmsub {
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
        check_asm_mc::<Fmsub>(&[
            ("fmsub s0, s1, s2, s3", 0x1F02_8C20),
            ("fmsub d0, d1, d2, d3", 0x1F42_8C20),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fmsub>(&["fmsub s0, s1, s2, d3", "fmsub q0, q1, q2, q3", "fmsub s0, s1, s2"]);
    }
}
