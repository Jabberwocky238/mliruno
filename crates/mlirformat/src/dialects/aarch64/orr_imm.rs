//! `aarch64.orr_imm`：ORR (immediate)，`orr <Rd|SP>, <Rn>, #bitmask`；别名 `mov <Rd|SP>, #值`。
//!
//! 编码与共用实现见 `logical_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::logical_imm::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// ORR (immediate)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OrrImm {
    /// 操作数 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为 SP）
    pub rd: Gpr,
    /// 位掩码立即数（截到位宽）
    pub imm: u64,
}

const FORM: Form = Form {
    op: "aarch64.orr_imm",
    mnemonic: "orr",
    opc: 1,
};

impl From<Fields> for OrrImm {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, imm: f.imm }
    }
}

impl OrrImm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            imm: self.imm,
        }
    }
}

impl<'a> Op<'a> for OrrImm {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "orr_imm";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for OrrImm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for OrrImm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for OrrImm {
    const MNEMONICS: &'static [&'static str] = &["orr", "mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for OrrImm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for OrrImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for OrrImm {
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
        check_asm_mc::<OrrImm>(&[
            ("orr x5, x6, #0xf0f0f0f0f0f0f0f0", 0xB204_CCC5),
            ("mov w7, #16711935", 0x3200_9FE7),
            ("mov x8, #6148914691236517205", 0xB200_F3E8),
            ("orr x0, xzr, #0xffff", 0xB240_3FE0),
            ("orr w1, wzr, #0xffff0000", 0x3210_3FE1),
            ("mov x2, #9223372036854775806", 0xB27F_F7E2),
            ("mov sp, #6148914691236517205", 0xB200_F3FF),
            ("orr x8, x9, #0x7fffffffffffffff", 0xB240_F928),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<OrrImm>(&["mov x0, #0xffff", "mov x0, #-1", "mov x0, #0x1234", "orr x0, x1, #0"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for OrrImm {}
impl crate::MemAccess for OrrImm {}
