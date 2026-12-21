//! `aarch64.sbfm`：SBFM，`sbfm <Rd>, <Rn>, #immr, #imms`；别名 `asr`、`sbfiz`、`sbfx`、`sxtb`、`sxth`、`sxtw`。
//!
//! 编码与共用实现见 `bitfield.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::bitfield::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// SBFM
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sbfm {
    /// 操作数 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 循环右移量
    pub immr: u8,
    /// 源位域最高位
    pub imms: u8,
}

const FORM: Form = Form {
    op: "aarch64.sbfm",
    mnemonic: "sbfm",
    opc: 0,
};

impl From<Fields> for Sbfm {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rd: f.rd,
            immr: f.immr,
            imms: f.imms,
        }
    }
}

impl Sbfm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            immr: self.immr,
            imms: self.imms,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Sbfm {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "sbfm";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Sbfm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Sbfm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Sbfm {
    const MNEMONICS: &'static [&'static str] = &["sbfm", "asr", "sbfiz", "sbfx", "sxtb", "sxth", "sxtw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sbfm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Sbfm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Sbfm {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sbfm>(&[
            ("sbfx x0, x1, #3, #8", 0x9343_2820),
            ("asr x2, x3, #5", 0x9345_FC62),
            ("asr w2, w3, #31", 0x131F_7C62),
            ("sbfiz x4, x5, #4, #8", 0x937C_1CA4),
            ("sbfx w6, w7, #2, #5", 0x1302_18E6),
            ("sxtb x8, w9", 0x9340_1D28),
            ("sxth w10, w11", 0x1300_3D6A),
            ("sxtw x12, w13", 0x9340_7DAC),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sbfm>(&[
            "sxtw w0, w1",
            "sxtb x0, x1",
            "asr x0, x1, #64",
            "sbfx x0, x1, #60, #8",
            "sbfiz w0, w1, #0, #0",
            "sbfm x0, w1, #0, #1",
            "lsr x0, x1, #1",
        ]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Sbfm {}
impl crate::MemAccess for Sbfm {}
