//! `aarch64.smaddl`：SMADDL（有符号长乘加），`smaddl <Rd>, <Rn>, <Rm>, <Ra>`；别名 `smull`（Ra 为零寄存器）。
//!
//! 编码与共用实现见 `threesrc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::reg::Gpr;
use super::threesrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// SMADDL：有符号长乘加
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Smaddl {
    /// 被乘数 Rn（W）
    pub rn: ValueId,
    /// 乘数 Rm（W）
    pub rm: ValueId,
    /// 累加数 Ra（编号 31 为零寄存器）
    pub ra: ValueId,
    /// 结果 Rd 的寄存器（只有 X）
    pub rd: Gpr,
}

const FORM: Form = Form {
    op: "aarch64.smaddl",
    mnemonic: "smaddl",
    alias: Some("smull"),
    op31: 1,
    sub: false,
};

impl From<Fields> for Smaddl {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd,
        }
    }
}

impl Smaddl {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd,
        }
    }
}

impl<'a> Op<'a> for Smaddl {
    const NAME: &str = "smaddl";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Smaddl {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Smaddl {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Smaddl {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Smaddl {
    const MNEMONICS: &'static [&'static str] = &["smaddl", "smull"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Smaddl {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Smaddl {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Smaddl {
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
        check_asm_mc::<Smaddl>(&[("smaddl x14, w15, w16, x17", 0x9B30_45EE), ("smull x18, w19, w20", 0x9B34_7E72)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Smaddl>(&["smaddl w0, w1, w2, w3", "smull x0, x1, x2"]);
    }
}
