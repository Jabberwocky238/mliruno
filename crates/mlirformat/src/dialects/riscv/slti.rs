//! `riscv.slti`：SLTI，`slti rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::itype::{Fields, Form};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SLTI：有符号小于立即数则置 1
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Slti {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 12 位有符号立即数，或 `%lo(..)` 符号
    pub imm: Lo12,
}

const FORM: Form = Form { op: "riscv.slti", mnemonic: "slti", aliases: &[], funct3: 2, word: false, rvc: &[] };

impl From<Fields> for Slti {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm }
    }
}

impl Slti {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone() }
    }
}

impl<'a> Op<'a> for Slti {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "slti";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Slti {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Slti {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Slti {
    const MNEMONICS: &'static [&'static str] = &["slti"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Slti {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Slti {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Slti {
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
        check_asm_mc::<Slti>(&[
            ("slti a0, a1, -1", 0xFFF5_A513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Slti>(&["slti a0, a1, 2048", "slti a0, a1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Slti {}
impl crate::MemAccess for Slti {}
