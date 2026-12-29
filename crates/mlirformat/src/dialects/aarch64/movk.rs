//! `aarch64.movk`：MOVK，`movk <Rd>, #imm16{, lsl #s}`：只改 Rd 的一个 16 位段。
//!
//! 编码与共用实现见 `movewide.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::movewide::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::HwRange;

/// MOVK
#[mlir::op(
    "aarch64.movk",
    format = "$rd_in ` ` `[` `imm16` `=` $imm16 `,` `hw` `=` $hw `]` attr-dict `:` type($rd_in) `->` type($rd)",
    traits(NoMemoryEffect, HwRange(hw, rd))
)]
#[derive(PartialEq)]
pub struct Movk {
    /// Rd 的旧值（寄存器与 `rd` 相同）
    #[dtype(reg = Gpr)]
    pub rd_in: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 写入的 16 位立即数
    pub imm16: u16,
    /// 写入第 hw 个 16 位段
    pub hw: u8,
}

const FORM: Form = Form {
    op: "aarch64.movk",
    mnemonic: "movk",
    opc: 3,
};

impl From<Fields> for Movk {
    fn from(f: Fields) -> Self {
        Self {
            rd_in: f.rd_in,
            rd: f.rd,
            imm16: f.imm16,
            hw: f.hw,
            ..Self::default()
        }
    }
}

impl Movk {
    fn fields(&self) -> Fields {
        Fields {
            rd_in: self.rd_in,
            rd: self.rd,
            imm16: self.imm16,
            hw: self.hw,
        }
    }
}

impl<'a> AsmParse<'a> for Movk {
    const MNEMONICS: &'static [&'static str] = &["movk"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Movk {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Movk {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Movk {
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
        check_asm_mc::<Movk>(&[("movk x7, #48879, lsl #16", 0xF2B7_DDE7), ("movk w8, #1", 0x7280_0028)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Movk>(&["mov x0, #1", "movk x0, #1, lsl #8", "movk w0, #1, lsl #32", "movz x0, #1"]);
    }
}