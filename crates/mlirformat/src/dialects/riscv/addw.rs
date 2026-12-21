//! `riscv.addw`：ADDW，`addw rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::rtype::{Fields, Form};
use super::reg::Gpr;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ADDW：低 32 位加，结果符号扩展
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Addw {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 源寄存器 rs2
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.addw", mnemonic: "addw", aliases: &[], funct7: 0x0, funct3: 0, word: true, rvc: &[Rvc::Addw] };

impl From<Fields> for Addw {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rs2: f.rs2, rd: f.rd }
    }
}

impl Addw {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rs2: self.rs2, rd: self.rd }
    }
}

impl<'a> Op<'a> for Addw {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "addw";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Addw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Addw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Addw {
    const MNEMONICS: &'static [&'static str] = &["addw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Addw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Addw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Addw {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Addw>(&[
            ("addw a0, a1, a2", 0x00C5_853B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Addw>(&["addw a0, a1", "addw a0, a1, 3"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Addw>(&[
            ("addw a0, a1, a0", &[0x2D, 0x9D]),
        ]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Addw {}
impl crate::MemAccess for Addw {}
