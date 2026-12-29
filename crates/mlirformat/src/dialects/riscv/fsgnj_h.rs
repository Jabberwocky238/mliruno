//! `riscv.fsgnj_h`：FSGNJ.H（Zfh 扩展），`fsgnj.h rd, rs1, rs2`。
//!
//! 汇编读写见 `frtype.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::frtype::{Alias, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// FSGNJ.H：半精度符号注入（取 rs2 的符号）
#[mlir::op(
    "riscv.fsgnj_h",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    mcfmt = "0010010 rs2:5 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FsgnjH {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
}

const FORM: Form = Form { op: "riscv.fsgnj_h", mnemonic: "fsgnj.h", alias: Alias::Same("fmv.h") };

impl<'a> AsmParse<'a> for FsgnjH {
    const MNEMONICS: &'static [&'static str] = &["fsgnj.h", "fmv.h"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rs2, rd)| Self { rs1, rs2, rd, ..Self::default() })
    }
}

impl AsmPrint for FsgnjH {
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
        check_asm_mc::<FsgnjH>(&[
            ("fsgnj.h fa0, fa1, fa2", 0x24C5_8553),
            ("fmv.h fa0, fa1", 0x24B5_8553),
            ("fmv.h ft3, ft4", 0x2442_01D3),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FsgnjH>(&["fsgnj.h fa0, fa1, fa2, rtz", "fmv.s fa0, fa1, fa2"]);
    }
}
