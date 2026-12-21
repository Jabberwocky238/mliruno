//! `aarch64.ands_imm`：ANDS (immediate)，`ands <Rd>, <Rn>, #bitmask`；别名 `tst <Rn>, #bitmask`。
//!
//! 编码与共用实现见 `logical_imm.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::logical_imm::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// ANDS (immediate)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AndsImm {
    /// 操作数 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 位掩码立即数（截到位宽）
    pub imm: u64,
}

const FORM: Form = Form {
    op: "aarch64.ands_imm",
    mnemonic: "ands",
    opc: 3,
};

impl From<Fields> for AndsImm {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, imm: f.imm }
    }
}

impl AndsImm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            imm: self.imm,
        }
    }
}

impl<'a> Op<'a> for AndsImm {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "ands_imm";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AndsImm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AndsImm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AndsImm {
    const MNEMONICS: &'static [&'static str] = &["ands", "tst"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AndsImm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AndsImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AndsImm {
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
        check_asm_mc::<AndsImm>(&[
            ("ands x11, x12, #0xfffffffffffffffe", 0xF27F_F98B),
            ("tst w13, #0x7", 0x7200_09BF),
            ("ands w14, w15, #0x3c", 0x721E_0DEE),
            ("tst x7, #0x3", 0xF240_04FF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AndsImm>(&["ands sp, x1, #1", "tst x0, #0", "ands x0, x1, #0x1234"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for AndsImm {}
impl crate::MemAccess for AndsImm {}
