//! `aarch64.fmadd`：FMADD，`fmadd <Rd>, <Rn>, <Rm>, <Ra>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp3src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp3src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FMADD：浮点乘加 Ra + Rn*Rm
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fmadd {
    /// 源 Rn
    pub rn: ValueId,
    /// 源 Rm
    pub rm: ValueId,
    /// 源 Ra（加数）
    pub ra: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.fmadd", mnemonic: "fmadd", opcode: 0 };

impl From<Fields> for Fmadd {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, ra: f.ra, rd: f.rd }
    }
}

impl Fmadd {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, ra: self.ra, rd: self.rd }
    }
}

impl<'a> Op<'a> for Fmadd {
    const NAME: &str = "fmadd";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fmadd {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fmadd {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fmadd {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fmadd {
    const MNEMONICS: &'static [&'static str] = &["fmadd"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fmadd {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fmadd {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fmadd {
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
        check_asm_mc::<Fmadd>(&[
            ("fmadd d0, d1, d2, d3", 0x1F42_0C20),
            ("fmadd s0, s1, s2, s3", 0x1F02_0C20),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fmadd>(&["fmadd s0, s1, s2, d3", "fmadd q0, q1, q2, q3", "fmadd s0, s1, s2"]);
    }
}
