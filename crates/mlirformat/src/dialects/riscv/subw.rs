//! `riscv.subw`：SUBW，`subw rd, rs1, rs2`。
//!
//! 编码与共用实现见 `rtype.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::rtype::{Fields, Form, Alias};
use super::reg::Gpr;
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SUBW：低 32 位减，结果符号扩展
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Subw {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 源寄存器 rs2
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.subw", mnemonic: "subw", aliases: &[Alias { rs1: true, mnemonic: "negw" }], funct7: 0x20, funct3: 0, word: true, rvc: &[Rvc::Subw] };

impl From<Fields> for Subw {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rs2: f.rs2, rd: f.rd }
    }
}

impl Subw {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rs2: self.rs2, rd: self.rd }
    }
}

impl<'a> Op<'a> for Subw {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "subw";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Subw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Subw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Subw {
    const MNEMONICS: &'static [&'static str] = &["subw", "negw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Subw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Subw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Subw {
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
        check_asm_mc::<Subw>(&[
            ("subw a0, a1, a2", 0x40C5_853B),
            ("negw a0, a1", 0x40B0_053B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Subw>(&["subw a0, a1", "subw a0, a1, 3"]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Subw>(&[
            ("subw a0, a0, a1", &[0x0D, 0x9D]),
        ]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Subw {}
impl crate::MemAccess for Subw {}
