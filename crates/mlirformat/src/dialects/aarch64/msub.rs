//! `aarch64.msub`：MSUB（乘减），`msub <Rd>, <Rn>, <Rm>, <Ra>`；别名 `mneg`（Ra 为零寄存器）。
//!
//! 编码与共用实现见 `threesrc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::reg::Gpr;
use super::threesrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// MSUB：乘减
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Msub {
    /// 被乘数 Rn
    pub rn: ValueId,
    /// 乘数 Rm
    pub rm: ValueId,
    /// 累加数 Ra（编号 31 为零寄存器）
    pub ra: ValueId,
    /// 结果 Rd 的寄存器
    pub rd: Gpr,
}

const FORM: Form = Form {
    op: "aarch64.msub",
    mnemonic: "msub",
    alias: Some("mneg"),
    op31: 0,
    sub: true,
};

impl From<Fields> for Msub {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd,
        }
    }
}

impl Msub {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd,
        }
    }
}

impl<'a> Op<'a> for Msub {
    const NAME: &str = "msub";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Msub {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Msub {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Msub {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Msub {
    const MNEMONICS: &'static [&'static str] = &["msub", "mneg"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Msub {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Msub {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Msub {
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
        check_asm_mc::<Msub>(&[("msub x7, x8, x9, x10", 0x9B09_A907), ("mneg w11, w12, w13", 0x1B0D_FD8B)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Msub>(&["msub w0, w1, w2, x3"]);
    }
}
