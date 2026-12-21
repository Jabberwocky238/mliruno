//! `riscv.c_fswsp`：C.FSWSP（C 扩展，RV32），`c.fswsp fa0, 8(sp)`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::cform::{Fields, Form};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// C.FSWSP：以 sp 为基址存单精度（RV32），`fsw rs2, imm(sp)`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CFswsp {
    /// 存的数据
    pub data: ValueId,
    /// 基址 rs1
    pub rs1: ValueId,
    /// 偏移
    pub imm: i64,
}

const FORM: Form = Form { op: "riscv.c_fswsp", rvc: Rvc::Fswsp };

impl From<Fields> for CFswsp {
    fn from(f: Fields) -> Self {
        Self { data: f.srcs.first().copied().unwrap_or_default(), rs1: f.srcs.get(1).copied().unwrap_or_default(), imm: f.imm }
    }
}

impl CFswsp {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.data, self.rs1], rd: None, imm: self.imm }
    }
}

impl<'a> Op<'a> for CFswsp {
    const NAME: &str = "c_fswsp";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CFswsp {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CFswsp {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CFswsp {
    const MNEMONICS: &'static [&'static str] = &["c.fswsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CFswsp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CFswsp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CFswsp {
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
        check_c::<CFswsp>(&[("c.fswsp fa0, 8(sp)", &[0x2A, 0xE4])]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for CFswsp {}
/// 写 rs1 + imm 处 4 字节
impl crate::MemAccess for CFswsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm, ..crate::Access::write(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
