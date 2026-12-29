//! `riscv.fle_h`：FLE.H（Zfh 扩展），`fle.h rd, rs1, rs2`。
//!
//! 汇编读写见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::frtype::{Alias, Form};
use super::reg::{Fpr, Gpr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// FLE.H：半精度比较小于等于则置 1
#[mlir::op(
    "riscv.fle_h",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    mcfmt = "1010010 rs2:5 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FleH {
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

const FORM: Form = Form { op: "riscv.fle_h", mnemonic: "fle.h", alias: Alias::Swap("fge.h") };

impl<'a> AsmParse<'a> for FleH {
    const MNEMONICS: &'static [&'static str] = &["fle.h", "fge.h"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for FleH {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FleH>(&[
            ("fle.h a0, fa1, fa2", 0xA4C5_8553),
            ("fle.h zero, ft0, ft1", 0xA410_0053),
            ("fle.h a0, fa2, fa1", 0xA4B6_0553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FleH>(&["fle.h fa0, fa1, fa2", "fle.h a0, a1, fa2"]);
    }
}
