//! `riscv.amominu_d`：AMOMINU.D：原子无符号取小（64 位），rd 得旧值，`amominu.d rd, rs2, (rs1)`。
//!
//! 汇编读写见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::amo::Form;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// AMOMINU.D：原子无符号取小（64 位）
#[mlir::op(
    "riscv.amominu_d",
    format = "$rs2 `,` $rs1 (`aq` $aq^)? (`rl` $rl^)? attr-dict `:` type($rs2) `,` type($rs1) `->` type($rd)",
    mcfmt = "11000 aq:1 rl:1 rs2:5 rs1:5 011 rd:5 0101111",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct AmominuD {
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

const FORM: Form = Form { op: "riscv.amominu_d", mnemonic: "amominu.d", funct5: 0x18, double: true, lr: false };

impl<'a> AsmParse<'a> for AmominuD {
    const MNEMONICS: &'static [&'static str] = &["amominu.d", "amominu.d.aq", "amominu.d.rl", "amominu.d.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs2, rs1, rd, aq, rl)| Self { rs2, rs1, rd, aq, rl, ..Self::default() })
    }
}

impl AsmPrint for AmominuD {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(Some(self.rs2), self.rs1, self.rd, self.aq, self.rl, ssa)
    }
}

impl crate::MemAccess for AmominuD {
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
        check_asm_mc::<AmominuD>(&[
            ("amominu.d a0, a2, (a1)", 0xC0C5_B52F),
            ("amominu.d.aq a0, a2, (a1)", 0xC4C5_B52F),
            ("amominu.d.rl s1, s2, (s3)", 0xC329_B4AF),
            ("amominu.d.aqrl zero, t1, (t2)", 0xC663_B02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AmominuD>(&["amominu.d a0, a2, 4(a1)", "amominu.d fa0, a2, (a1)"]);
    }
}
