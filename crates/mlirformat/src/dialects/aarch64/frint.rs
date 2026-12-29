//! `aarch64.frint`：FRINT[NPMZAXI]，舍入到整数值（结果仍是浮点），`frint<舍入> <Rd>, <Rn>`；舍入方式是参数。
//!
//! 编码与共用实现见 `fp1src.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::Round;
use super::fp1src::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// FRINT[NPMZAXI]：舍入到整数值
#[mlir::op(
    "aarch64.frint",
    format = "$rn ` ` `[` `round` `=` $round `]` attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct Frint {
    /// 源 Rn
    #[dtype(reg = Fpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d，与源同宽）
    #[dtype]
    pub rd: Fpr,
    /// 舍入方式
    pub round: Round,
}

const FORM: Form = Form { op: "aarch64.frint", mnemonic: "frint", opcode: 0b001000, convert: false, frint: true };

impl From<Fields> for Frint {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, round: f.round, ..Self::default() }
    }
}

impl Frint {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, round: self.round, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Frint>;

impl Checked for Frint {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Frint {
    const MNEMONICS: &'static [&'static str] = &["frintn", "frintp", "frintm", "frintz", "frinta", "frintx", "frinti"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Frint {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Frint {
    const MATCH: &'static [(u64, u64)] = &[FORM.frint_pattern(0), FORM.frint_pattern(1), FORM.frint_pattern(2), FORM.frint_pattern(3), FORM.frint_pattern(4), FORM.frint_pattern(5), FORM.frint_pattern(6)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Frint {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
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