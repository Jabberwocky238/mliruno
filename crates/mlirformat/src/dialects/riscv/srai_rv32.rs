//! `riscv.srai_rv32`：SRAI（RV32，移位量 5 位），`srai rd, rs1, shamt`。
//!
//! 编码与共用实现见 `shift.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_srai_rv32::CSraiRv32;
use super::rvc::Rvc;
use super::reg::Gpr;
use super::shift::Form;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, UImm};

/// SRAI：算术右移立即数
#[mlir::op(
    "riscv.srai_rv32",
    format = "$rs1 ` ` `[` `shamt` `=` $shamt `]` attr-dict `:` type($rs1) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SraiRv32 {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 移位量
    pub shamt: UImm<5>,
}

const FORM: Form = Form { op: "riscv.srai_rv32", mnemonic: "srai", funct3: 5, arith: true, rv32: true };

impl<'a> AsmParse<'a> for SraiRv32 {
    const MNEMONICS: &'static [&'static str] = &["srai"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rd, shamt)| Self { rs1, rd, shamt: UImm(shamt.into()), ..Self::default() })
    }
}

impl AsmPrint for SraiRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rd, self.shamt.0, ssa)
    }
}

impl<'a> MCParse<'a> for SraiRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rd, shamt)| Self { rs1, rd, shamt: UImm(shamt.into()), ..Self::default() })
    }
}

impl MCPrint for SraiRv32 {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if c.put(CSraiRv32 { rs1: self.rs1, rd: self.rd.into(), imm: ImmIn(i64::from(self.shamt.0)), ..Default::default() }) {
            return Ok(());
        }
        FORM.mc_print(self.rs1, self.rd, self.shamt.0, ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc_rv32, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SraiRv32>(&[
            ("srai a0, a1, 31", 0x41F5_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SraiRv32>(&["srai a0, a1, 32"]);
    }

    /// C 扩展（RV32）：参考编码来自 llvm-mc -triple=riscv32 -mattr=+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc_rv32::<SraiRv32>(&[
            ("srai s0, s0, 31", &[0x7D, 0x84]),
            ("srai a0, a1, 31", &[0x13, 0xD5, 0xF5, 0x41]),
        ]);
    }
}
