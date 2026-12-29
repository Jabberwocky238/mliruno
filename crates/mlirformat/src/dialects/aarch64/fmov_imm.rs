//! `aarch64.fmov_imm`：FMOV（立即数），`fmov <Rd>, #imm`，装入 ±(1 + k/16) × 2^n（n ∈ -3..=4）。
//!
//! 编码与共用实现见 `fpimm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::fpimm::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// FMOV：浮点立即数装入
#[mlir::op(
    "aarch64.fmov_imm",
    format = "` ` `[` `imm8` `=` $imm8 `]` attr-dict `:` `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct FmovImm {
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    #[dtype]
    pub rd: Fpr,
    /// 8 位浮点立即数编码（值见 `fpimm.rs`）
    pub imm8: u8,
}

const FORM: Form = Form { op: "aarch64.fmov_imm", mnemonic: "fmov" };

impl From<Fields> for FmovImm {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, imm8: f.imm8, ..Self::default() }
    }
}

impl FmovImm {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, imm8: self.imm8 }
    }

    /// 把值 `v` 装进 `rd` 的 `fmov #imm`；`v` 不是 8 位浮点立即数能表示的（±(16..31)/16 × 2^(-3..4)）为 `None`
    pub fn of(rd: Fpr, v: f64) -> Option<Self> {
        super::fpimm::encode(v).map(|imm8| Self { rd, imm8, ..Self::default() })
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<FmovImm>;

impl Checked for FmovImm {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for FmovImm {
    const MNEMONICS: &'static [&'static str] = &["fmov"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FmovImm {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FmovImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FmovImm {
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
        check_asm_mc::<FmovImm>(&[
            ("fmov d0, #1.00000000", 0x1E6E_1000),
            ("fmov s0, #-2.50000000", 0x1E30_9000),
            ("fmov d0, #0.12500000", 0x1E68_1000),
            ("fmov h0, #31.00000000", 0x1EE7_F000),
            ("fmov d0, #0.18750000", 0x1E69_1000),
            ("fmov s1, #-0.13281250", 0x1E38_3001),
            ("fmov d2, #2.00000000", 0x1E60_1002),
            ("fmov h3, #-1.00000000", 0x1EFE_1003),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmovImm>(&["fmov d0, #0.0", "fmov d0, #0.1", "fmov d0, #32.0", "fmov q0, #1.0", "fmov d0, #x"]);
    }
}