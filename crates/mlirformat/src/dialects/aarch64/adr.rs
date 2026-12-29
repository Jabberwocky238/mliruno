//! `aarch64.adr`：ADR，`adr <Xd>, <symbol>` / `adr <Xd>, #<偏移>`。
//!
//! 编码与共用实现见 `pcaddr.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::common::{Checked, Encodable};
use super::pcaddr::{Fields, Form};
use super::reg::Gpr;
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// ADR
#[mlir::op(
    "aarch64.adr",
    format = "$target attr-dict `:` `->` type($rd)",
    traits(NoMemoryEffect, Fits())
)]
#[derive(PartialEq)]
pub struct Adr {
    /// 结果寄存器（只能是 x，编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 目标：符号或已知字节偏移
    pub target: PcRel,
}

const FORM: Form = Form { op: "aarch64.adr", mnemonic: "adr", page: false };

impl From<Fields> for Adr {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, target: f.target, ..Self::default() }
    }
}

impl Adr {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, target: self.target.clone() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Adr>;

impl Checked for Adr {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Adr {
    const MNEMONICS: &'static [&'static str] = &["adr"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Adr {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Adr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Adr {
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
        check_asm_mc::<Adr>(&[
            ("adr x0, #4", 0x1000_0020),
            ("adr x3, #-1048576", 0x1080_0003),
            ("adr x30, #1048575", 0x707F_FFFE),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Adr>(&["adr w0, #4", "adr x0, #1048576", "adr sp, #4"]);
    }
}