//! `riscv.amoswap_d`：AMOSWAP.D：原子交换（64 位），rd 得旧值，`amoswap.d rd, rs2, (rs1)`。
//!
//! 编码与共用实现见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::amo::Form;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// AMOSWAP.D：原子交换（64 位）
#[mlir::op(
    "riscv.amoswap_d",
    format = "$rs2 `,` $rs1 (`aq` $aq^)? (`rl` $rl^)? attr-dict `:` type($rs2) `,` type($rs1) `->` type($rd)",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct AmoswapD {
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

const FORM: Form = Form { op: "riscv.amoswap_d", mnemonic: "amoswap.d", funct5: 0x1, double: true, lr: false };

impl<'a> AsmParse<'a> for AmoswapD {
    const MNEMONICS: &'static [&'static str] = &["amoswap.d", "amoswap.d.aq", "amoswap.d.rl", "amoswap.d.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs2, rs1, rd, aq, rl)| Self { rs2, rs1, rd, aq, rl, ..Self::default() })
    }
}

impl AsmPrint for AmoswapD {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(Some(self.rs2), self.rs1, self.rd, self.aq, self.rl, ssa)
    }
}

impl<'a> MCParse<'a> for AmoswapD {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs2, rs1, rd, aq, rl)| Self { rs2, rs1, rd, aq, rl, ..Self::default() })
    }
}

impl MCPrint for AmoswapD {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(Some(self.rs2), self.rs1, self.rd, self.aq, self.rl, ssa)?);
        Ok(())
    }
}

impl crate::MemAccess for AmoswapD {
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
        check_asm_mc::<AmoswapD>(&[
            ("amoswap.d a0, a2, (a1)", 0x08C5_B52F),
            ("amoswap.d.aq a0, a2, (a1)", 0x0CC5_B52F),
            ("amoswap.d.rl s1, s2, (s3)", 0x0B29_B4AF),
            ("amoswap.d.aqrl zero, t1, (t2)", 0x0E63_B02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AmoswapD>(&["amoswap.d a0, a2, 4(a1)", "amoswap.d fa0, a2, (a1)"]);
    }
}
