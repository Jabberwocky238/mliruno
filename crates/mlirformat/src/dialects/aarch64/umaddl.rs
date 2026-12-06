//! `aarch64.umaddl`：UMADDL（无符号长乘加），`umaddl <Rd>, <Rn>, <Rm>, <Ra>`；别名 `umull`（Ra 为零寄存器）。
//!
//! 编码与共用实现见 `threesrc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::reg::Gpr;
use super::threesrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// UMADDL：无符号长乘加
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Umaddl {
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
    op: "aarch64.umaddl",
    mnemonic: "umaddl",
    alias: Some("umull"),
    op31: 5,
    sub: false,
};

impl From<Fields> for Umaddl {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd,
        }
    }
}

impl Umaddl {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd,
        }
    }
}

impl<'a> Op<'a> for Umaddl {
    const NAME: &str = "umaddl";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Umaddl {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Umaddl {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Umaddl {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Umaddl {
    const MNEMONICS: &'static [&'static str] = &["umaddl", "umull"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Umaddl {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Umaddl {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Umaddl {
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
        check_asm_mc::<Umaddl>(&[("umaddl x0, w1, w2, x3", 0x9BA2_0C20), ("umull x4, w5, w6", 0x9BA6_7CA4)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Umaddl>(&["umull w0, w1, w2"]);
    }
}
