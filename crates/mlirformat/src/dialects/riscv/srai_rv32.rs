//! `riscv.srai_rv32`：SRAI（RV32，移位量 5 位），`srai rd, rs1, shamt`。
//!
//! 编码与共用实现见 `shift.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::shift::{Fields, Form};
use super::reg::Gpr;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SRAI：算术右移立即数
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SraiRv32 {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 移位量
    pub shamt: u8,
}

const FORM: Form = Form { op: "riscv.srai_rv32", mnemonic: "srai", funct3: 5, arith: true, rv32: true, rvc: &[Rvc::Srai32] };

impl From<Fields> for SraiRv32 {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, shamt: f.shamt }
    }
}

impl SraiRv32 {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, shamt: self.shamt }
    }
}

impl<'a> Op<'a> for SraiRv32 {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "srai_rv32";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SraiRv32 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SraiRv32 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SraiRv32 {
    const MNEMONICS: &'static [&'static str] = &["srai"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SraiRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SraiRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SraiRv32 {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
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

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for SraiRv32 {}
impl crate::MemAccess for SraiRv32 {}
