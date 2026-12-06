//! `aarch64.umsubl`：UMSUBL（无符号长乘减），`umsubl <Rd>, <Rn>, <Rm>, <Ra>`；别名 `umnegl`（Ra 为零寄存器）。
//!
//! 编码与共用实现见 `threesrc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::reg::Gpr;
use super::threesrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// UMSUBL：无符号长乘减
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Umsubl {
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
    op: "aarch64.umsubl",
    mnemonic: "umsubl",
    alias: Some("umnegl"),
    op31: 5,
    sub: true,
};

impl From<Fields> for Umsubl {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd,
        }
    }
}

impl Umsubl {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd,
        }
    }
}

impl<'a> Op<'a> for Umsubl {
    const NAME: &str = "umsubl";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Umsubl {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Umsubl {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Umsubl {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Umsubl {
    const MNEMONICS: &'static [&'static str] = &["umsubl", "umnegl"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Umsubl {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Umsubl {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Umsubl {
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
        check_asm_mc::<Umsubl>(&[("umsubl x7, w8, w9, x10", 0x9BA9_A907), ("umnegl x11, w12, w13", 0x9BAD_FD8B)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Umsubl>(&["umnegl x0, x1, x2"]);
    }
}
