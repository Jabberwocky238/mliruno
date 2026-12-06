//! `aarch64.fcsel`：FCSEL，浮点条件选择，`fcsel <Rd>, <Rn>, <Rm>, <cond>`。
//!
//! 编码与共用实现见 `fpcsel.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpcsel::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCSEL：浮点条件选择
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fcsel {
    /// 条件成立时取的 Rn
    pub rn: ValueId,
    /// 条件不成立时取的 Rm
    pub rm: ValueId,
    /// 读入的条件标志（`!aarch64.nzcv`）
    pub flags: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
    /// 条件编码 0..=15
    pub cond: u8,
}

const FORM: Form = Form { op: "aarch64.fcsel", mnemonic: "fcsel" };

impl From<Fields> for Fcsel {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, flags: f.flags, rd: f.rd, cond: f.cond }
    }
}

impl Fcsel {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, flags: self.flags, rd: self.rd, cond: self.cond }
    }
}

impl<'a> Op<'a> for Fcsel {
    const NAME: &str = "fcsel";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fcsel {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fcsel {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fcsel {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fcsel {
    const MNEMONICS: &'static [&'static str] = &["fcsel"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcsel {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcsel {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcsel {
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
        check_asm_mc::<Fcsel>(&[
            ("fcsel d0, d1, d2, eq", 0x1E62_0C20),
            ("fcsel s0, s1, s2, lt", 0x1E22_BC20),
            ("fcsel h0, h1, h2, ne", 0x1EE2_1C20),
            ("fcsel d31, d30, d29, al", 0x1E7D_EFDF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcsel>(&["fcsel s0, s1, d2, eq", "fcsel s0, s1, s2, xx", "fcsel q0, q1, q2, eq"]);
    }
}
