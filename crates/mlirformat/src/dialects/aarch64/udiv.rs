//! `aarch64.udiv`：UDIV（无符号除法），`udiv <Rd>, <Rn>, <Rm>`。
//!
//! 编码与共用实现见 `twosrc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::reg::Gpr;
use super::twosrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// UDIV：无符号除法
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Udiv {
    /// 操作数 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器）
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
}

const FORM: Form = Form {
    op: "aarch64.udiv",
    mnemonic: "udiv",
    alias: None,
    opcode: 2,
};

impl From<Fields> for Udiv {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, rd: f.rd }
    }
}

impl Udiv {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rd: self.rd,
        }
    }
}

impl<'a> Op<'a> for Udiv {
    const NAME: &str = "udiv";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Udiv {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Udiv {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Udiv {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Udiv {
    const MNEMONICS: &'static [&'static str] = &["udiv"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Udiv {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Udiv {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Udiv {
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
        check_asm_mc::<Udiv>(&[("udiv x0, x1, x2", 0x9AC2_0820)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Udiv>(&["udiv x0, x1, w2", "udiv x0, x1"]);
    }
}
