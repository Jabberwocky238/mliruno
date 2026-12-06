//! `aarch64.smsubl`：SMSUBL（有符号长乘减），`smsubl <Rd>, <Rn>, <Rm>, <Ra>`；别名 `smnegl`（Ra 为零寄存器）。
//!
//! 编码与共用实现见 `threesrc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::reg::Gpr;
use super::threesrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// SMSUBL：有符号长乘减
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Smsubl {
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
    op: "aarch64.smsubl",
    mnemonic: "smsubl",
    alias: Some("smnegl"),
    op31: 1,
    sub: true,
};

impl From<Fields> for Smsubl {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd,
        }
    }
}

impl Smsubl {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd,
        }
    }
}

impl<'a> Op<'a> for Smsubl {
    const NAME: &str = "smsubl";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Smsubl {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Smsubl {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Smsubl {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Smsubl {
    const MNEMONICS: &'static [&'static str] = &["smsubl", "smnegl"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Smsubl {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Smsubl {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Smsubl {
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
        check_asm_mc::<Smsubl>(&[("smsubl x21, w22, w23, x24", 0x9B37_E2D5), ("smnegl x25, w26, w27", 0x9B3B_FF59)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Smsubl>(&["smsubl x0, w1, w2, w3"]);
    }
}
