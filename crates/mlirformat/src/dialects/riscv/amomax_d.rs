//! `riscv.amomax_d`：AMOMAX.D：原子有符号取大（64 位），rd 得旧值，`amomax.d rd, rs2, (rs1)`。
//!
//! 汇编读写见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::amo::Form;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// AMOMAX.D：原子有符号取大（64 位）
#[mlir::op(
    "riscv.amomax_d",
    format = "$rs2 `,` $rs1 (`aq` $aq^)? (`rl` $rl^)? attr-dict `:` type($rs2) `,` type($rs1) `->` type($rd)",
    mcfmt = "10100 aq:1 rl:1 rs2:5 rs1:5 011 rd:5 0101111",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct AmomaxD {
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

const FORM: Form = Form { op: "riscv.amomax_d", mnemonic: "amomax.d", funct5: 0x14, double: true, lr: false };

impl<'a> AsmParse<'a> for AmomaxD {
    const MNEMONICS: &'static [&'static str] = &["amomax.d", "amomax.d.aq", "amomax.d.rl", "amomax.d.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs2, rs1, rd, aq, rl)| Self { rs2, rs1, rd, aq, rl, ..Self::default() })
    }
}

impl AsmPrint for AmomaxD {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(Some(self.rs2), self.rs1, self.rd, self.aq, self.rl, ssa)
    }
}

impl crate::MemAccess for AmomaxD {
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
        check_asm_mc::<AmomaxD>(&[
            ("amomax.d a0, a2, (a1)", 0xA0C5_B52F),
            ("amomax.d.aq a0, a2, (a1)", 0xA4C5_B52F),
            ("amomax.d.rl s1, s2, (s3)", 0xA329_B4AF),
            ("amomax.d.aqrl zero, t1, (t2)", 0xA663_B02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AmomaxD>(&["amomax.d a0, a2, 4(a1)", "amomax.d fa0, a2, (a1)"]);
    }
}
