//! `riscv.c_srli_rv32`：C.SRLI（C 扩展，RV32），`c.srli a1, 31`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::cform::{Fields, Form};
use super::reg::{AnyReg, Gpr};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// C.SRLI：逻辑右移（RV32，移位量 5 位），`srli rd', rd', shamt`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CSrliRv32 {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 立即数
    pub imm: i64,
}

const FORM: Form = Form { op: "riscv.c_srli_rv32", rvc: Rvc::Srli32 };

/// 结果寄存器（通用）
fn gpr(r: Option<AnyReg>) -> Gpr {
    match r {
        Some(AnyReg::X(g)) => g,
        _ => Gpr::default(),
    }
}

impl From<Fields> for CSrliRv32 {
    fn from(f: Fields) -> Self {
        Self { rs1: f.srcs.first().copied().unwrap_or_default(), rd: gpr(f.rd), imm: f.imm }
    }
}

impl CSrliRv32 {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.rs1], rd: Some(AnyReg::X(self.rd)), imm: self.imm }
    }
}

impl<'a> Op<'a> for CSrliRv32 {
    const TRAITS: &[&str] = &[mlircontext::Traits::NO_MEMORY_EFFECT];
    const NAME: &str = "c_srli_rv32";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CSrliRv32 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CSrliRv32 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CSrliRv32 {
    const MNEMONICS: &'static [&'static str] = &["c.srli"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CSrliRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CSrliRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CSrliRv32 {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+c,+f -show-encoding
    #[test]
    fn encodings() {
        check_c::<CSrliRv32>(&[("c.srli a1, 31", &[0xFD, 0x81])]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for CSrliRv32 {}
impl crate::MemAccess for CSrliRv32 {}
