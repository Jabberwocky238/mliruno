//! `aarch64.fmov_to_gp`：FMOV，`fmov <Rd>, <Rn>`（浮点寄存器按位搬到通用寄存器）。
//!
//! 编码与共用实现见 `fpint.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::fpint::{Fields, Form};
use super::reg::{FpSize, Gpr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// FMOV：浮点寄存器按位搬到通用寄存器
#[mlir::op(
    "aarch64.fmov_to_gp",
    format = "$rn ` ` `[` `from` `=` $from `]` attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct FmovToGp {
    /// 源 Rn（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 源的宽度（h / s / d）
    pub from: FpSize,
}

const FORM: Form = Form { op: "aarch64.fmov_to_gp", fmov: true };

impl From<Fields> for FmovToGp {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, from: f.from, ..Self::default() }
    }
}

impl FmovToGp {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, from: self.from, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<FmovToGp>;

impl Checked for FmovToGp {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for FmovToGp {
    const MNEMONICS: &'static [&'static str] = &["fmov"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FmovToGp {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FmovToGp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(0)];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FmovToGp {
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
        check_asm_mc::<FmovToGp>(&[
            ("fmov w0, s1", 0x1E26_0020),
            ("fmov x0, d1", 0x9E66_0020),
            ("fmov w0, h1", 0x1EE6_0020),
            ("fmov x0, h1", 0x9EE6_0020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmovToGp>(&["fmov x0, q1", "fmov sp, d1", "fmov x0, x1", "fmov x0, s1", "fmov w0, d1"]);
    }
}