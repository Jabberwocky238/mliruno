//! `aarch64.fcmpe`：FCMPE，`fcmpe <Rn>, <Rm>`；结果写条件标志 NZCV。
//!
//! 编码与共用实现见 `fpcmp.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpcmp::{Fields, Form};
use super::reg::FpSize;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCMPE：浮点比较（遇 quiet NaN 也报异常）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fcmpe {
    /// 源 Rn
    pub rn: ValueId,
    /// 源 Rm
    pub rm: ValueId,
    /// 比较宽度（h / s / d）
    pub size: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcmpe", mnemonic: "fcmpe", signal: true, zero: false };

impl From<Fields> for Fcmpe {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, size: f.size }
    }
}

impl Fcmpe {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rm: self.rm, size: self.size }
    }
}

impl<'a> Op<'a> for Fcmpe {
    const NAME: &str = "fcmpe";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fcmpe {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fcmpe {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fcmpe {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fcmpe {
    const MNEMONICS: &'static [&'static str] = &["fcmpe"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcmpe {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcmpe {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcmpe {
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
        check_asm_mc::<Fcmpe>(&[
            ("fcmpe d0, d1", 0x1E61_2010),
            ("fcmpe h0, h1", 0x1EE1_2010),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcmpe>(&["fcmpe s0, d1", "fcmpe q0, q1", "fcmpe s0"]);
    }
}
