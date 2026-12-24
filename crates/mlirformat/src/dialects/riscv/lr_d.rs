//! `riscv.lr_d`：LR.D：保留取双字，`lr.d rd, (rs1)`。
//!
//! 编码与共用实现见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::amo::Form;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// LR.D：保留取双字（64 位）
#[mlir::op(
    "riscv.lr_d",
    format = "$rs1 (`aq` $aq^)? (`rl` $rl^)? attr-dict `:` type($rs1) `->` type($rd)",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct LrD {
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

const FORM: Form = Form { op: "riscv.lr_d", mnemonic: "lr.d", funct5: 0x2, double: true, lr: true };

impl<'a> AsmParse<'a> for LrD {
    const MNEMONICS: &'static [&'static str] = &["lr.d", "lr.d.aq", "lr.d.rl", "lr.d.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(_, rs1, rd, aq, rl)| Self { rs1, rd, aq, rl, ..Self::default() })
    }
}

impl AsmPrint for LrD {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(None, self.rs1, self.rd, self.aq, self.rl, ssa)
    }
}

impl<'a> MCParse<'a> for LrD {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(_, rs1, rd, aq, rl)| Self { rs1, rd, aq, rl, ..Self::default() })
    }
}

impl MCPrint for LrD {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(None, self.rs1, self.rd, self.aq, self.rl, ssa)?);
        Ok(())
    }
}

impl crate::MemAccess for LrD {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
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
        check_asm_mc::<LrD>(&[
            ("lr.d a0, (a1)", 0x1005_B52F),
            ("lr.d.aq a0, (a1)", 0x1405_B52F),
            ("lr.d.rl t0, (sp)", 0x1201_32AF),
            ("lr.d.aqrl zero, (a1)", 0x1605_B02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<LrD>(&["lr.d a0, a2, (a1)", "lr.d.x a0, (a1)", "lr.d a0, 0(a1)"]);
    }
}
