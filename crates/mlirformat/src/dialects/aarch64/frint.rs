//! `aarch64.frint`：FRINT[NPMZAXI]，舍入到整数值（结果仍是浮点），`frint<舍入> <Rd>, <Rn>`；舍入方式是参数。
//!
//! 编码与共用实现见 `fp1src.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::fp1src::{Fields, Form};
use super::reg::Fpr;
use super::common::Round;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FRINT[NPMZAXI]：舍入到整数值
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Frint {
    /// 源 Rn
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d，与源同宽）
    pub rd: Fpr,
    /// 舍入方式
    pub round: Round,
}

const FORM: Form = Form { op: "aarch64.frint", mnemonic: "frint", opcode: 0b001000, convert: false, frint: true };

impl From<Fields> for Frint {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, round: f.round }
    }
}

impl Frint {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, round: self.round, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Frint {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "frint";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Frint {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Frint {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Frint {
    const MNEMONICS: &'static [&'static str] = &["frintn", "frintp", "frintm", "frintz", "frinta", "frintx", "frinti"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Frint {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Frint {
    const MATCH: &'static [(u64, u64)] = &[FORM.frint_pattern(0), FORM.frint_pattern(1), FORM.frint_pattern(2), FORM.frint_pattern(3), FORM.frint_pattern(4), FORM.frint_pattern(5), FORM.frint_pattern(6)];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Frint {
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
        check_asm_mc::<Frint>(&[
            ("frintn d0, d1", 0x1E64_4020),
            ("frintn s0, s1", 0x1E24_4020),
            ("frintp s0, s1", 0x1E24_C020),
            ("frintp d0, d1", 0x1E64_C020),
            ("frintm d0, d1", 0x1E65_4020),
            ("frintm s0, s1", 0x1E25_4020),
            ("frintz d0, d1", 0x1E65_C020),
            ("frintz s0, s1", 0x1E25_C020),
            ("frinta d0, d1", 0x1E66_4020),
            ("frinta s0, s1", 0x1E26_4020),
            ("frintx d0, d1", 0x1E67_4020),
            ("frintx s0, s1", 0x1E27_4020),
            ("frinti s0, s1", 0x1E27_C020),
            ("frinti d0, d1", 0x1E67_C020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Frint>(&["frintq d0, d1", "frint d0, d1", "frintz s0, d1", "frintz q0, q1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Frint {}
impl crate::MemAccess for Frint {}
