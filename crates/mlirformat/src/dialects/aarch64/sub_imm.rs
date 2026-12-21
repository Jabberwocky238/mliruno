//! `aarch64.sub_imm`：SUB (immediate)，`sub <Xd|SP>, <Xn|SP>, #imm{, lsl #12}`。
//!
//! 编码与共用实现见 `addsub_imm.rs`（sf 1 0 100010 sh imm12 Rn Rd）。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::addsub_imm::{Fields, Form};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McOut, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, ParseError, PrintError, Printer, SsaCfg};

/// SUB (immediate)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubImm {
    /// 操作数 Rn（编号 31 为 SP），寄存器在它的类型上
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为 SP）
    pub rd: Gpr,
    /// 12 位无符号立即数
    pub imm12: u16,
    /// 立即数左移 12 位
    pub lsl12: bool,
}

const FORM: Form = Form {
    op: "aarch64.sub_imm",
    mnemonic: "sub",
    sub: true,
    flags: false,
};

impl From<Fields> for SubImm {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rd: f.rd,
            imm12: f.imm.imm().unwrap_or(0) as u16,
            lsl12: f.lsl12,
        }
    }
}

impl SubImm {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rd: self.rd,
            imm: Lo12::Imm(self.imm12.into()),
            lsl12: self.lsl12,
        }
    }
}

impl<'a> Op<'a> for SubImm {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "sub_imm";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for SubImm {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for SubImm {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for SubImm {
    const MNEMONICS: &'static [&'static str] = &["sub"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for SubImm {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for SubImm {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for SubImm {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SubImm>(&[("sub x0, x1, #16", 0xD100_4020), ("sub sp, sp, #32", 0xD100_83FF), ("sub w4, w5, #4095, lsl #12", 0x517F_FCA4)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SubImm>(&["sub x0, xzr, #1", "mov sp, x1", "sub x0, x1, #4096", "sub x0, x1, :lo12:foo"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for SubImm {}
impl crate::MemAccess for SubImm {}
