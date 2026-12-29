//! `riscv.slt`：SLT，`slt rd, rs1, rs2`。
//!
//! 汇编读写见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::reg::Gpr;
use super::rtype::{Alias, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// SLT：有符号小于则置 1
#[mlir::op(
    "riscv.slt",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    mcfmt = "0000000 rs2:5 rs1:5 010 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Slt {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源寄存器 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.slt", mnemonic: "slt", aliases: &[Alias { rs1: false, mnemonic: "sltz" }, Alias { rs1: true, mnemonic: "sgtz" }], funct7: 0x0, funct3: 2, word: false };

impl<'a> AsmParse<'a> for Slt {
    const MNEMONICS: &'static [&'static str] = &["slt", "sltz", "sgtz"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for Slt {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Slt>(&[
            ("slt a0, a1, a2", 0x00C5_A533),
            ("sltz a0, a1", 0x0005_A533),
            ("sgtz a0, a1", 0x00B0_2533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Slt>(&["slt a0, a1", "slt a0, a1, 3"]);
    }
}
