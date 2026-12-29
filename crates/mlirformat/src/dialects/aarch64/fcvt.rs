//! `aarch64.fcvt`：FCVT，浮点精度转换，`fcvt <Rd>, <Rn>`（h / s / d 之间）。
//!
//! 编码与共用实现见 `fp1src.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::fp1src::{Fields, Form};
use super::reg::{Fpr, FpSize};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// FCVT：浮点精度转换
#[mlir::op(
    "aarch64.fcvt",
    format = "$rn ` ` `[` `from` `=` $from `]` attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct Fcvt {
    /// 源 Rn
    #[dtype(reg = Fpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    #[dtype]
    pub rd: Fpr,
    /// 源的宽度（与结果不同）
    pub from: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcvt", mnemonic: "fcvt", opcode: 0b000100, convert: true, frint: false };

impl From<Fields> for Fcvt {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, from: f.from, ..Self::default() }
    }
}

impl Fcvt {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, from: self.from, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Fcvt>;

impl Checked for Fcvt {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Fcvt {
    const MNEMONICS: &'static [&'static str] = &["fcvt"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcvt {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcvt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcvt {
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
        check_asm_mc::<Fcvt>(&[
            ("fcvt d0, s1", 0x1E22_C020),
            ("fcvt s0, d1", 0x1E62_4020),
            ("fcvt h0, d1", 0x1E63_C020),
            ("fcvt d0, h1", 0x1EE2_C020),
            ("fcvt s0, h1", 0x1EE2_4020),
            ("fcvt h0, s1", 0x1E23_C020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcvt>(&["fcvt d0, d1", "fcvt q0, s1", "fcvt s0, b1"]);
    }
}