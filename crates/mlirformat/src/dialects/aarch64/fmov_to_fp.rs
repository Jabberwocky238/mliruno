//! `aarch64.fmov_to_fp`：FMOV，`fmov <Rd>, <Rn>`（通用寄存器按位搬到浮点寄存器）。
//!
//! 编码与共用实现见 `intfp.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::intfp::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// FMOV：通用寄存器按位搬到浮点寄存器
#[mlir::op(
    "aarch64.fmov_to_fp",
    format = "$rn (`wide` $wide^)? attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct FmovToFp {
    /// 源 Rn（通用寄存器，编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    #[dtype]
    pub rd: Fpr,
    /// 源是 64 位（`x`）
    pub wide: bool,
}

const FORM: Form = Form { op: "aarch64.fmov_to_fp", fmov: true };

impl From<Fields> for FmovToFp {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, wide: f.wide, ..Self::default() }
    }
}

impl FmovToFp {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, wide: self.wide, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<FmovToFp>;

impl Checked for FmovToFp {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for FmovToFp {
    const MNEMONICS: &'static [&'static str] = &["fmov"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FmovToFp {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FmovToFp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FmovToFp {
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
        check_asm_mc::<FmovToFp>(&[
            ("fmov s0, w1", 0x1E27_0020),
            ("fmov d0, x1", 0x9E67_0020),
            ("fmov h0, w1", 0x1EE7_0020),
            ("fmov h0, x1", 0x9EE7_0020),
            ("fmov d0, xzr", 0x9E67_03E0),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmovToFp>(&["fmov q0, x1", "fmov d0, sp", "fmov d0, d1", "fmov s0, x1", "fmov d0, w1"]);
    }
}