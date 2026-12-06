//! `aarch64.fcmpe_zero`：FCMPE，`fcmpe <Rn>, #0.0`；结果写条件标志 NZCV。
//!
//! 编码与共用实现见 `fpcmp.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpcmp::{Fields, Form};
use super::reg::FpSize;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCMPE：浮点与 0.0 比较（遇 quiet NaN 也报异常）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FcmpeZero {
    /// 源 Rn
    pub rn: ValueId,
    /// 比较宽度（h / s / d）
    pub size: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcmpe_zero", mnemonic: "fcmpe", signal: true, zero: true };

impl From<Fields> for FcmpeZero {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, size: f.size }
    }
}

impl FcmpeZero {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, size: self.size, ..Fields::default() }
    }
}

impl<'a> Op<'a> for FcmpeZero {
    const NAME: &str = "fcmpe_zero";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for FcmpeZero {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FcmpeZero {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FcmpeZero {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FcmpeZero {
    const MNEMONICS: &'static [&'static str] = &["fcmpe"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FcmpeZero {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FcmpeZero {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FcmpeZero {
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
        check_asm_mc::<FcmpeZero>(&[
            ("fcmpe s0, #0.0", 0x1E20_2018),
            ("fcmpe d0, #0.0", 0x1E60_2018),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcmpeZero>(&["fcmpe s0, #1.0", "fcmpe q0, #0.0"]);
    }
}
