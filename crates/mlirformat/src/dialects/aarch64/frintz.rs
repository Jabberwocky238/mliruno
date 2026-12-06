//! `aarch64.frintz`：FRINTZ，`frintz <Rd>, <Rn>`（标量 h / s / d）。
//!
//! 编码与共用实现见 `fp1src.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fp1src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FRINTZ：舍入到整数（向零）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Frintz {
    /// 源 Rn
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d，与源同宽）
    pub rd: Fpr,
}

const FORM: Form = Form { op: "aarch64.frintz", mnemonic: "frintz", opcode: 11, convert: false };

impl From<Fields> for Frintz {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd }
    }
}

impl Frintz {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Frintz {
    const NAME: &str = "frintz";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Frintz {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Frintz {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Frintz {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Frintz {
    const MNEMONICS: &'static [&'static str] = &["frintz"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Frintz {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Frintz {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Frintz {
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
        check_asm_mc::<Frintz>(&[
            ("frintz d0, d1", 0x1E65_C020),
            ("frintz s0, s1", 0x1E25_C020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Frintz>(&["frintz s0, d1", "frintz q0, q1", "frintz s0"]);
    }
}
