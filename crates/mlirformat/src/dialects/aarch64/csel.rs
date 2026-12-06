//! `aarch64.csel`：CSEL（条件选择），`csel <Rd>, <Rn>, <Rm>, <cond>`。
//!
//! 编码与共用实现见 `condsel.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::condsel::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// CSEL：条件选择
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Csel {
    /// 条件成立时取的 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 条件不成立时取的 Rm（编号 31 为零寄存器），先变换
    pub rm: ValueId,
    /// 读入的条件标志（`!aarch64.nzcv`）
    pub flags: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 条件编码 0..=15
    pub cond: u8,
}

const FORM: Form = Form {
    op: "aarch64.csel",
    mnemonic: "csel",
    kind: 0,
};

impl From<Fields> for Csel {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            flags: f.flags,
            rd: f.rd,
            cond: f.cond,
        }
    }
}

impl Csel {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            flags: self.flags,
            rd: self.rd,
            cond: self.cond,
        }
    }
}

impl<'a> Op<'a> for Csel {
    const NAME: &str = "csel";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Csel {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Csel {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Csel {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Csel {
    const MNEMONICS: &'static [&'static str] = &["csel"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csel {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Csel {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Csel {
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
        check_asm_mc::<Csel>(&[
            ("csel x0, x1, x2, eq", 0x9A82_0020),
            ("csel w3, w4, w5, al", 0x1A85_E083),
            ("csel x0, x1, x2, hs", 0x9A82_2020),
            ("csel x0, x1, x2, lo", 0x9A82_3020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csel>(&["csel x0, x1, w2, eq", "csel x0, x1, x2, xx", "csel x0, x1, x2"]);
    }
}
