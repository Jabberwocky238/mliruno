//! `aarch64.movn`：MOVN，`movn <Rd>, #imm16{, lsl #s}`；别名 `mov <Rd>, #值`（值 = ~(imm16 << s)）。
//!
//! 编码与共用实现见 `movewide.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::movewide::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// MOVN
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Movn {
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 16 位立即数（取反前）
    pub imm16: u16,
    /// 左移 16 × hw 位
    pub hw: u8,
}

const FORM: Form = Form {
    op: "aarch64.movn",
    mnemonic: "movn",
    opc: 0,
};

impl From<Fields> for Movn {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, imm16: f.imm16, hw: f.hw }
    }
}

impl Movn {
    fn fields(&self) -> Fields {
        Fields {
            rd: self.rd,
            imm16: self.imm16,
            hw: self.hw,
            ..Fields::default()
        }
    }
}

impl<'a> Op<'a> for Movn {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "movn";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Movn {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Movn {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Movn {
    const MNEMONICS: &'static [&'static str] = &["movn", "mov"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Movn {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Movn {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Movn {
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
        check_asm_mc::<Movn>(&[
            ("mov x3, #-1", 0x9280_0003),
            ("movn w4, #65535", 0x129F_FFE4),
            ("mov x5, #-20014547599361", 0x92C2_4685),
            ("movn w6, #0, lsl #16", 0x12A0_0006),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Movn>(&["mov x0, #1", "mov x0, #0", "movn w0, #1, lsl #32", "movn x0, #65536"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Movn {}
impl crate::MemAccess for Movn {}
