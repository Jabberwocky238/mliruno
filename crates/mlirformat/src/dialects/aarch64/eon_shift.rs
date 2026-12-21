//! `aarch64.eon_shift`：EON (shifted register)，`eon <Rd>, <Rn>, <Rm>{, <shift> #n}`。
//!
//! 编码与共用实现见 `logical_shift.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::logical_shift::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// EON (shifted register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EonShift {
    /// 操作数 Rn（编号 31 为零寄存器）
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器），先移位
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 移位种类：0 lsl，1 lsr，2 asr，3 ror
    pub shift: u8,
    /// 移位量
    pub amount: u8,
}

const FORM: Form = Form {
    op: "aarch64.eon_shift",
    mnemonic: "eon",
    opc: 2,
    not: true,
};

impl From<Fields> for EonShift {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            rd: f.rd,
            shift: f.shift,
            amount: f.amount,
        }
    }
}

impl EonShift {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rd: self.rd,
            shift: self.shift,
            amount: self.amount,
        }
    }
}

impl<'a> Op<'a> for EonShift {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "eon_shift";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for EonShift {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for EonShift {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for EonShift {
    const MNEMONICS: &'static [&'static str] = &["eon"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for EonShift {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for EonShift {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for EonShift {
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
        check_asm_mc::<EonShift>(&[("eon w28, w29, w30", 0x4A3E_03BC)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<EonShift>(&["eon w0, w1, w2, lsl #32"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for EonShift {}
impl crate::MemAccess for EonShift {}
