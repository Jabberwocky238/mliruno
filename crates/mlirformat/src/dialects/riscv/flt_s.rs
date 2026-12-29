//! `riscv.flt_s`：FLT.S，`flt.s rd, rs1, rs2`。
//!
//! 汇编读写见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::frtype::{Alias, Form};
use super::reg::{Fpr, Gpr};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// FLT.S：单精度比较小于则置 1
#[mlir::op(
    "riscv.flt_s",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    mcfmt = "1010000 rs2:5 rs1:5 001 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FltS {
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

const FORM: Form = Form { op: "riscv.flt_s", mnemonic: "flt.s", alias: Alias::Swap("fgt.s") };

impl<'a> AsmParse<'a> for FltS {
    const MNEMONICS: &'static [&'static str] = &["flt.s", "fgt.s"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for FltS {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rs2, self.rd, ssa)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FltS>(&[
            ("flt.s a0, fa1, fa2", 0xA0C5_9553),
            ("flt.s zero, ft0, ft1", 0xA010_1053),
            ("flt.s a0, fa2, fa1", 0xA0B6_1553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FltS>(&["flt.s fa0, fa1, fa2", "flt.s a0, a1, fa2"]);
    }
}
