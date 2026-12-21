//! `aarch64.fmov_imm`：FMOV（立即数），`fmov <Rd>, #imm`，装入 ±(1 + k/16) × 2^n（n ∈ -3..=4）。
//!
//! 编码与共用实现见 `fpimm.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::fpimm::{Fields, Form};
use super::reg::Fpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FMOV：浮点立即数装入
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FmovImm {
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    pub rd: Fpr,
    /// 8 位浮点立即数编码（值见 `fpimm.rs`）
    pub imm8: u8,
}

const FORM: Form = Form { op: "aarch64.fmov_imm", mnemonic: "fmov" };

impl From<Fields> for FmovImm {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, imm8: f.imm8 }
    }
}

impl FmovImm {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, imm8: self.imm8 }
    }

    /// 把值 `v` 装进 `rd` 的 `fmov #imm`；`v` 不是 8 位浮点立即数能表示的（±(16..31)/16 × 2^(-3..4)）为 `None`
    pub fn of(rd: Fpr, v: f64) -> Option<Self> {
        super::fpimm::encode(v).map(|imm8| Self { rd, imm8 })
    }
}

impl<'a> Op<'a> for FmovImm {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "fmov_imm";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for FmovImm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for FmovImm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for FmovImm {
    const MNEMONICS: &'static [&'static str] = &["fmov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for FmovImm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for FmovImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for FmovImm {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmovImm>(&[
            ("fmov d0, #1.00000000", 0x1E6E_1000),
            ("fmov s0, #-2.50000000", 0x1E30_9000),
            ("fmov d0, #0.12500000", 0x1E68_1000),
            ("fmov h0, #31.00000000", 0x1EE7_F000),
            ("fmov d0, #0.18750000", 0x1E69_1000),
            ("fmov s1, #-0.13281250", 0x1E38_3001),
            ("fmov d2, #2.00000000", 0x1E60_1002),
            ("fmov h3, #-1.00000000", 0x1EFE_1003),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmovImm>(&["fmov d0, #0.0", "fmov d0, #0.1", "fmov d0, #32.0", "fmov q0, #1.0", "fmov d0, #x"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for FmovImm {}
impl crate::MemAccess for FmovImm {}
