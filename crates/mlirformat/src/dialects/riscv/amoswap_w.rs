//! `riscv.amoswap_w`：AMOSWAP.W：原子交换（32 位），rd 得旧值，`amoswap.w rd, rs2, (rs1)`。
//!
//! 汇编读写见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::amo::Form;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// AMOSWAP.W：原子交换（32 位）
#[mlir::op(
    "riscv.amoswap_w",
    format = "$rs2 `,` $rs1 (`aq` $aq^)? (`rl` $rl^)? attr-dict `:` type($rs2) `,` type($rs1) `->` type($rd)",
    mcfmt = "00001 aq:1 rl:1 rs2:5 rs1:5 010 rd:5 0101111",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct AmoswapW {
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

const FORM: Form = Form { op: "riscv.amoswap_w", mnemonic: "amoswap.w", funct5: 0x1, double: false, lr: false };

impl<'a> AsmParse<'a> for AmoswapW {
    const MNEMONICS: &'static [&'static str] = &["amoswap.w", "amoswap.w.aq", "amoswap.w.rl", "amoswap.w.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs2, rs1, rd, aq, rl)| Self { rs2, rs1, rd, aq, rl, ..Self::default() })
    }
}

impl AsmPrint for AmoswapW {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(Some(self.rs2), self.rs1, self.rd, self.aq, self.rl, ssa)
    }
}

impl crate::MemAccess for AmoswapW {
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
        check_asm_mc::<AmoswapW>(&[
            ("amoswap.w a0, a2, (a1)", 0x08C5_A52F),
            ("amoswap.w.aq a0, a2, (a1)", 0x0CC5_A52F),
            ("amoswap.w.rl s1, s2, (s3)", 0x0B29_A4AF),
            ("amoswap.w.aqrl zero, t1, (t2)", 0x0E63_A02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AmoswapW>(&["amoswap.w a0, a2, 4(a1)", "amoswap.w fa0, a2, (a1)"]);
    }
}
