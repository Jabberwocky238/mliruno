//! `aarch64.fcmp_zero`：FCMP，`fcmp <Rn>, #0.0`；结果写条件标志 NZCV。
//!
//! 编码与共用实现见 `fpcmp.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpcmp::{Fields, Form};
use super::reg::FpSize;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCMP：浮点与 0.0 比较
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FcmpZero {
    /// 源 Rn
    pub rn: ValueId,
    /// 比较宽度（h / s / d）
    pub size: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcmp_zero", mnemonic: "fcmp", signal: false, zero: true };

impl From<Fields> for FcmpZero {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, size: f.size }
    }
}

impl FcmpZero {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, size: self.size, ..Fields::default() }
    }
}

impl<'a> Op<'a> for FcmpZero {
    const NAME: &str = "fcmp_zero";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FcmpZero {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FcmpZero {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FcmpZero {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FcmpZero {
    const MNEMONICS: &'static [&'static str] = &["fcmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FcmpZero {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FcmpZero {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FcmpZero {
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
        check_asm_mc::<FcmpZero>(&[
            ("fcmp d0, #0.0", 0x1E60_2008),
            ("fcmp s0, #0.0", 0x1E20_2008),
            ("fcmp h0, #0.0", 0x1EE0_2008),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcmpZero>(&["fcmp s0, #1.0", "fcmp q0, #0.0"]);
    }
}
