//! `aarch64.and_imm`：AND (immediate)，`and <Rd|SP>, <Rn>, #bitmask`。
//!
//! 编码与共用实现见 `logical_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::logical_imm::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::BitMask;

/// AND (immediate)
#[mlir::op(
    "aarch64.and_imm",
    format = "$rn ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rn) `->` type($rd)",
    traits(NoMemoryEffect, BitMask(imm, rd))
)]
#[derive(PartialEq)]
pub struct AndImm {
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
    op: "aarch64.and_imm",
    mnemonic: "and",
    opc: 0,
};

impl From<Fields> for AndImm {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, imm: f.imm, ..Self::default() }
    }
}

impl AndImm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            imm: self.imm,
        }
    }
}

impl<'a> AsmParse<'a> for AndImm {
    const MNEMONICS: &'static [&'static str] = &["and"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AndImm {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AndImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AndImm {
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
        check_asm_mc::<AndImm>(&[
            ("and x0, x1, #0xff", 0x9240_1C20),
            ("and w2, w3, #0x80000000", 0x1201_0062),
            ("and sp, x4, #0x5555555555555555", 0x9200_F09F),
            ("and w3, w4, #0x1", 0x1200_0083),
            ("and x10, x11, #0x3333333333333333", 0x9200_E56A),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AndImm>(&[
            "and x0, x1, #0",
            "and x0, x1, #-1",
            "and w0, w1, #0xffffffff",
            "and x0, x1, #0x1234",
            "and x0, w1, #1",
            "and x0, sp, #1",
            "and w0, w1, #0x100000000",
        ]);
    }
}