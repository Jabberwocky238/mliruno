//! `riscv.xori`：XORI，`xori rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::itype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// XORI：异或立即数
#[mlir::op(
    "riscv.xori",
    format = "$rs1 `` $imm (`(` $pair^ `)`)? attr-dict `:` type($rs1) (`,` type($pair)^)? `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Xori {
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

const FORM: Form = Form { op: "riscv.xori", mnemonic: "xori", aliases: &[Alias::Imm("not", -1)], funct3: 4, word: false };

impl From<Fields> for Xori {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm, pair: f.pair, ..Self::default() }
    }
}

impl Xori {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone(), pair: self.pair }
    }
}

impl<'a> AsmParse<'a> for Xori {
    const MNEMONICS: &'static [&'static str] = &["xori", "not"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Xori {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Xori {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Xori {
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
        check_asm_mc::<Xori>(&[
            ("not a0, a1", 0xFFF5_C513),
            ("xori a0, a1, 5", 0x0055_C513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Xori>(&["xori a0, a1, 2048", "xori a0, a1"]);
    }
}
