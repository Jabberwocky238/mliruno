//! `aarch64.eor_imm`：EOR (immediate)，`eor <Rd|SP>, <Rn>, #bitmask`。
//!
//! 编码与共用实现见 `logical_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::logical_imm::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::BitMask;

/// EOR (immediate)
#[mlir::op(
    "aarch64.eor_imm",
    format = "$rn ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, BitMask(imm, rd))
)]
#[derive(PartialEq)]
pub struct EorImm {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为 SP）
    #[dtype]
    pub rd: Gpr,
    /// 位掩码立即数（截到位宽）
    pub imm: u64,
}

const FORM: Form = Form {
    op: "aarch64.eor_imm",
    mnemonic: "eor",
    opc: 2,
};

impl From<Fields> for EorImm {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, imm: f.imm, ..Self::default() }
    }
}

impl EorImm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            imm: self.imm,
        }
    }
}

impl<'a> AsmParse<'a> for EorImm {
    const MNEMONICS: &'static [&'static str] = &["eor"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for EorImm {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for EorImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for EorImm {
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
        check_asm_mc::<EorImm>(&[("eor x9, x10, #0x1", 0xD240_0149), ("eor w5, w6, #0xfffffffe", 0x521F_78C5)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<EorImm>(&["eor x0, x1, #0", "eor x0, x1, #0x1234"]);
    }
}