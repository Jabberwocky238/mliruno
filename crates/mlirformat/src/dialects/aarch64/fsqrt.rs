//! `aarch64.fsqrt`：FSQRT，`fsqrt <Rd>, <Rn>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp1src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp1src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FSQRT：浮点平方根
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fsqrt {
    /// 源 Rn
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d，与源同宽）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.fsqrt", mnemonic: "fsqrt", opcode: 3, convert: false, frint: false };

impl From<Fields> for Fsqrt {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd }
    }
}

impl Fsqrt {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Fsqrt {
    const NAME: &str = "fsqrt";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fsqrt {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fsqrt {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fsqrt {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fsqrt {
    const MNEMONICS: &'static [&'static str] = &["fsqrt"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fsqrt {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fsqrt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fsqrt {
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
        check_asm_mc::<Fsqrt>(&[
            ("fsqrt d0, d1", 0x1E61_C020),
            ("fsqrt s0, s1", 0x1E21_C020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fsqrt>(&["fsqrt s0, d1", "fsqrt q0, q1", "fsqrt s0"]);
    }
}
