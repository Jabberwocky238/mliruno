//! `riscv.sltiu`：SLTIU，`sltiu rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::itype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// SLTIU：无符号小于立即数则置 1
#[mlir::op(
    "riscv.sltiu",
    format = "$rs1 `` $imm (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sltiu {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 12 位有符号立即数，或 `%lo(..)` 符号
    pub imm: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`imm` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = imm)]
    pub pair: Option<ValueId>,
}

const FORM: Form = Form { op: "riscv.sltiu", mnemonic: "sltiu", aliases: &[Alias::Imm("seqz", 1)], funct3: 3, word: false };

impl From<Fields> for Sltiu {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm, pair: f.pair, ..Self::default() }
    }
}

impl Sltiu {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone(), pair: self.pair }
    }
}

impl<'a> AsmParse<'a> for Sltiu {
    const MNEMONICS: &'static [&'static str] = &["sltiu", "seqz"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sltiu {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Sltiu {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Sltiu {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sltiu>(&[
            ("seqz a0, a1", 0x0015_B513),
            ("sltiu a0, a1, -1", 0xFFF5_B513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sltiu>(&["sltiu a0, a1, 2048", "sltiu a0, a1"]);
    }
}
