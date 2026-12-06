//! `aarch64.fcmp`：FCMP，`fcmp <Rn>, <Rm>`；结果写条件标志 NZCV。
//!
//! 编码与共用实现见 `fpcmp.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpcmp::{Fields, Form};
use super::reg::FpSize;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCMP：浮点比较
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fcmp {
    /// 源 Rn
    pub rn: ValueId,
    /// 源 Rm
    pub rm: ValueId,
    /// 比较宽度（h / s / d）
    pub size: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcmp", mnemonic: "fcmp", signal: false, zero: false };

impl From<Fields> for Fcmp {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, size: f.size }
    }
}

impl Fcmp {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, size: self.size }
    }
}

impl<'a> Op<'a> for Fcmp {
    const NAME: &str = "fcmp";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fcmp {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fcmp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fcmp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fcmp {
    const MNEMONICS: &'static [&'static str] = &["fcmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcmp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcmp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcmp {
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
        check_asm_mc::<Fcmp>(&[
            ("fcmp s0, s1", 0x1E21_2000),
            ("fcmp h0, h1", 0x1EE1_2000),
            ("fcmp d0, d1", 0x1E61_2000),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcmp>(&["fcmp s0, d1", "fcmp q0, q1", "fcmp s0"]);
    }
}
