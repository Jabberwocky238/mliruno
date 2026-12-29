//! `riscv.auipc`：AUIPC：PC 加高 20 位，`auipc rd, imm`（`%pcrel_hi(foo)`）。
//!
//! 编码与共用实现见 `upper.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::upper::{Fields, Form};
use super::fixups::PCREL_HI20;
use super::reg::Gpr;
use super::symbol::Hi20;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// AUIPC：PC 加高 20 位
#[mlir::op(
    "riscv.auipc",
    format = "$imm attr-dict `:` `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Auipc {
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 20 位立即数，或符号
    pub imm: Hi20,
}

const FORM: Form = Form { op: "riscv.auipc", mnemonic: "auipc", modifier: "pcrel_hi", fixup: PCREL_HI20, opcode: 0x17 };

impl From<Fields> for Auipc {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, imm: f.imm, ..Self::default() }
    }
}

impl Auipc {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, imm: self.imm.clone() }
    }
}

impl<'a> AsmParse<'a> for Auipc {
    const MNEMONICS: &'static [&'static str] = &["auipc"];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Auipc {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Auipc {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Auipc {
    fn mc_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Auipc>(&[
            ("auipc a0, 1", 0x0000_1517),
            ("auipc t1, 0", 0x0000_0317),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Auipc>(&["auipc a0, %hi(foo)"]);
    }
}