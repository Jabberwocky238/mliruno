//! `riscv.lr_w`：LR.W：保留取字，`lr.w rd, (rs1)`。
//!
//! 汇编读写见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::amo::Form;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// LR.W：保留取字（32 位）
#[mlir::op(
    "riscv.lr_w",
    format = "$rs1 (`aq` $aq^)? (`rl` $rl^)? attr-dict `:` type($rs1) `->` type($rd)",
    mcfmt = "00010 aq:1 rl:1 00000 rs1:5 010 rd:5 0101111",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct LrW {
    /// 地址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器（取到的值）
    #[dtype]
    pub rd: Gpr,
    /// 获取定序（`.aq`）
    pub aq: bool,
    /// 释放定序（`.rl`）
    pub rl: bool,
}

const FORM: Form = Form { op: "riscv.lr_w", mnemonic: "lr.w", funct5: 0x2, double: false, lr: true };

impl<'a> AsmParse<'a> for LrW {
    const MNEMONICS: &'static [&'static str] = &["lr.w", "lr.w.aq", "lr.w.rl", "lr.w.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(_, rs1, rd, aq, rl)| Self { rs1, rd, aq, rl, ..Self::default() })
    }
}

impl AsmPrint for LrW {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(None, self.rs1, self.rd, self.aq, self.rl, ssa)
    }
}

impl crate::MemAccess for LrW {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.accesses(self.rs1))
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<LrW>(&[
            ("lr.w a0, (a1)", 0x1005_A52F),
            ("lr.w.aq a0, (a1)", 0x1405_A52F),
            ("lr.w.rl t0, (sp)", 0x1201_22AF),
            ("lr.w.aqrl zero, (a1)", 0x1605_A02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LrW>(&["lr.w a0, a2, (a1)", "lr.w.x a0, (a1)", "lr.w a0, 0(a1)"]);
    }
}
