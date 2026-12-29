//! `aarch64.adrp`：ADRP，`adrp <Xd>, <symbol>` / `adrp <Xd>, #<偏移>`。
//!
//! 编码与共用实现见 `pcaddr.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::common::{Checked, Encodable};
use super::pcaddr::{Fields, Form};
use super::reg::Gpr;
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// ADRP
#[mlir::op(
    "aarch64.adrp",
    format = "$target attr-dict `:` `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct Adrp {
    /// 结果寄存器（只能是 x，编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.adrp", mnemonic: "adrp", page: true };

impl From<Fields> for Adrp {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, target: f.target, ..Self::default() }
    }
}

impl Adrp {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, target: self.target.clone() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Adrp>;

impl Checked for Adrp {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Adrp {
    const MNEMONICS: &'static [&'static str] = &["adrp"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Adrp {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Adrp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Adrp {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Adrp>(&[
            ("adrp x1, #4096", 0xB000_0001),
            ("adrp x2, #-4294967296", 0x9080_0002),
            ("adrp x29, #4294963200", 0xF07F_FFFD),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Adrp>(&["adrp x0, #4095", "adrp x0, #4294967296", "adrp w0, foo"]);
    }
}