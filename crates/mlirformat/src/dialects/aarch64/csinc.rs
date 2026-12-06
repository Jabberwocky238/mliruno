//! `aarch64.csinc`：CSINC（条件选择加一），`csinc <Rd>, <Rn>, <Rm>, <cond>`；别名 `cset`、`cinc`。
//!
//! 编码与共用实现见 `condsel.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::condsel::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// CSINC：条件选择加一
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Csinc {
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
    op: "aarch64.csinc",
    mnemonic: "csinc",
    kind: 1,
};

impl From<Fields> for Csinc {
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

impl Csinc {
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

impl<'a> Op<'a> for Csinc {
    const NAME: &str = "csinc";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Csinc {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Csinc {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Csinc {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Csinc {
    const MNEMONICS: &'static [&'static str] = &["csinc", "cset", "cinc"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csinc {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Csinc {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Csinc {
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
        check_asm_mc::<Csinc>(&[
            ("csinc x6, x7, x8, ne", 0x9A88_14E6),
            ("cset x9, ne", 0x9A9F_07E9),
            ("cinc w10, w11, ge", 0x1A8B_B56A),
            ("csinc x12, x13, x13, al", 0x9A8D_E5AC),
            ("csinc x14, xzr, xzr, nv", 0x9A9F_F7EE),
            ("cinc x0, x1, ls", 0x9A81_8420),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csinc>(&["cset x0, al", "cinc x0, x1, nv"]);
    }
}
