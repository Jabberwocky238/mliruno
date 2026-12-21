//! `riscv.xori`：XORI，`xori rd, rs1, imm`。
//!
//! 编码与共用实现见 `itype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::itype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// XORI：异或立即数
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Xori {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 12 位有符号立即数，或 `%lo(..)` 符号
    pub imm: Lo12,
}

const FORM: Form = Form { op: "riscv.xori", mnemonic: "xori", aliases: &[Alias::Imm("not", -1)], funct3: 4, word: false, rvc: &[] };

impl From<Fields> for Xori {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, imm: f.imm }
    }
}

impl Xori {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, imm: self.imm.clone() }
    }
}

impl<'a> Op<'a> for Xori {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "xori";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Xori {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Xori {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Xori {
    const MNEMONICS: &'static [&'static str] = &["xori", "not"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Xori {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Xori {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Xori {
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
        check_asm_mc::<Xori>(&[
            ("not a0, a1", 0xFFF5_C513),
            ("xori a0, a1, 5", 0x0055_C513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Xori>(&["xori a0, a1, 2048", "xori a0, a1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Xori {}
impl crate::MemAccess for Xori {}
