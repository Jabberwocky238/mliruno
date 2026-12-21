//! `riscv.slt`：SLT，`slt rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::rtype::{Fields, Form, Alias};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SLT：有符号小于则置 1
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Slt {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 源寄存器 rs2
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.slt", mnemonic: "slt", aliases: &[Alias { rs1: false, mnemonic: "sltz" }, Alias { rs1: true, mnemonic: "sgtz" }], funct7: 0x0, funct3: 2, word: false, rvc: &[] };

impl From<Fields> for Slt {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rs2: f.rs2, rd: f.rd }
    }
}

impl Slt {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rs2: self.rs2, rd: self.rd }
    }
}

impl<'a> Op<'a> for Slt {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "slt";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Slt {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Slt {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Slt {
    const MNEMONICS: &'static [&'static str] = &["slt", "sltz", "sgtz"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Slt {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Slt {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Slt {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Slt>(&[
            ("slt a0, a1, a2", 0x00C5_A533),
            ("sltz a0, a1", 0x0005_A533),
            ("sgtz a0, a1", 0x00B0_2533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Slt>(&["slt a0, a1", "slt a0, a1, 3"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Slt {}
impl crate::MemAccess for Slt {}
