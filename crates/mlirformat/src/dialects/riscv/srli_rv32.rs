//! `riscv.srli_rv32`：SRLI（RV32，移位量 5 位），`srli rd, rs1, shamt`。
//!
//! 编码与共用实现见 `shift.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::c_srli_rv32::CSrliRv32;
use super::rvc::Rvc;
use super::reg::Gpr;
use super::shift::Form;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ImmIn, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, UImm};

/// SRLI：逻辑右移立即数
#[mlir::op(
    "riscv.srli_rv32",
    format = "$rs1 ` ` `[` `shamt` `=` $shamt `]` attr-dict `:` type($rs1) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SrliRv32 {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 移位量
    pub shamt: UImm<5>,
}

const FORM: Form = Form { op: "riscv.srli_rv32", mnemonic: "srli", funct3: 5, arith: false, rv32: true };

impl<'a> AsmParse<'a> for SrliRv32 {
    const MNEMONICS: &'static [&'static str] = &["srli"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(|(rs1, rd, shamt)| Self { rs1, rd, shamt: UImm(shamt.into()), ..Self::default() })
    }
}

impl AsmPrint for SrliRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(self.rs1, self.rd, self.shamt.0, ssa)
    }
}

impl<'a> MCParse<'a> for SrliRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(|(rs1, rd, shamt)| Self { rs1, rd, shamt: UImm(shamt.into()), ..Self::default() })
    }
}

impl MCPrint for SrliRv32 {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if c.put(CSrliRv32 { rs1: self.rs1, rd: self.rd.into(), imm: ImmIn(i64::from(self.shamt.0)), ..Default::default() }) {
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
        check_asm_mc::<SrliRv32>(&[
            ("srli a0, a1, 31", 0x01F5_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SrliRv32>(&["srli a0, a1, 32"]);
    }

    /// C 扩展（RV32）：参考编码来自 llvm-mc -triple=riscv32 -mattr=+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc_rv32::<SrliRv32>(&[
            ("srli s0, s0, 31", &[0x7D, 0x80]),
            ("srli a0, a1, 31", &[0x13, 0xD5, 0xF5, 0x01]),
        ]);
    }
}
