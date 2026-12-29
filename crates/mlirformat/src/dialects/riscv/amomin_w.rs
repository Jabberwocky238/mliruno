//! `riscv.amomin_w`：AMOMIN.W：原子有符号取小（32 位），rd 得旧值，`amomin.w rd, rs2, (rs1)`。
//!
//! 汇编读写见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::amo::Form;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// AMOMIN.W：原子有符号取小（32 位）
#[mlir::op(
    "riscv.amomin_w",
    format = "$rs2 `,` $rs1 (`aq` $aq^)? (`rl` $rl^)? attr-dict `:` type($rs2) `,` type($rs1) `->` type($rd)",
    mcfmt = "10000 aq:1 rl:1 rs2:5 rs1:5 010 rd:5 0101111",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct AmominW {
    /// 数据 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 地址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 获取定序（`.aq`）
    pub aq: bool,
    /// 释放定序（`.rl`）
    pub rl: bool,
}

const FORM: Form = Form { op: "riscv.amomin_w", mnemonic: "amomin.w", funct5: 0x10, double: false, lr: false };

impl<'a> AsmParse<'a> for AmominW {
    const MNEMONICS: &'static [&'static str] = &["amomin.w", "amomin.w.aq", "amomin.w.rl", "amomin.w.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs2, rs1, rd, aq, rl)| Self { rs2, rs1, rd, aq, rl, ..Self::default() })
    }
}

impl AsmPrint for AmominW {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(Some(self.rs2), self.rs1, self.rd, self.aq, self.rl, ssa)
    }
}

impl crate::MemAccess for AmominW {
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
        check_asm_mc::<AmominW>(&[
            ("amomin.w a0, a2, (a1)", 0x80C5_A52F),
            ("amomin.w.aq a0, a2, (a1)", 0x84C5_A52F),
            ("amomin.w.rl s1, s2, (s3)", 0x8329_A4AF),
            ("amomin.w.aqrl zero, t1, (t2)", 0x8663_A02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AmominW>(&["amomin.w a0, a2, 4(a1)", "amomin.w fa0, a2, (a1)"]);
    }
}
