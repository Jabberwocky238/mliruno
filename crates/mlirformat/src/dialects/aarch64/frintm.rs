//! `aarch64.frintm`：FRINTM，`frintm <Rd>, <Rn>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp1src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp1src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FRINTM：舍入到整数（向负无穷）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Frintm {
    /// 源 Rn
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d，与源同宽）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.frintm", mnemonic: "frintm", opcode: 10, convert: false };

impl From<Fields> for Frintm {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd }
    }
}

impl Frintm {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Frintm {
    const NAME: &str = "frintm";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Frintm {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Frintm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Frintm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Frintm {
    const MNEMONICS: &'static [&'static str] = &["frintm"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Frintm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Frintm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Frintm {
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
        check_asm_mc::<Frintm>(&[
            ("frintm d0, d1", 0x1E65_4020),
            ("frintm s0, s1", 0x1E25_4020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Frintm>(&["frintm s0, d1", "frintm q0, q1", "frintm s0"]);
    }
}
