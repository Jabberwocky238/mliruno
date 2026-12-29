//! `riscv.fle_q`：FLE.Q（Q 扩展），`fle.q rd, rs1, rs2`。
//!
//! 汇编读写见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::frtype::{Alias, Form};
use super::reg::{Fpr, Gpr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// FLE.Q：四精度比较小于等于则置 1
#[mlir::op(
    "riscv.fle_q",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    mcfmt = "1010011 rs2:5 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FleQ {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
    /// 结果 rd 的通用寄存器
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.fle_q", mnemonic: "fle.q", alias: Alias::Swap("fge.q") };

impl<'a> AsmParse<'a> for FleQ {
    const MNEMONICS: &'static [&'static str] = &["fle.q", "fge.q"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for FleQ {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FleQ>(&[
            ("fle.q a0, fa1, fa2", 0xA6C5_8553),
            ("fle.q zero, ft0, ft1", 0xA610_0053),
            ("fle.q a0, fa2, fa1", 0xA6B6_0553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FleQ>(&["fle.q fa0, fa1, fa2", "fle.q a0, a1, fa2"]);
    }
}
