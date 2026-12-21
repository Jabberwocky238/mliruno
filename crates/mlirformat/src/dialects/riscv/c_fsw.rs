//! `riscv.c_fsw`：C.FSW（C 扩展，RV32），`c.fsw fa0, 8(a1)`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::cform::{Fields, Form};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// C.FSW：存单精度（RV32），`fsw rs2', imm(rs1')`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CFsw {
    /// 存的数据
    pub data: ValueId,
    /// 基址 rs1
    pub rs1: ValueId,
    /// 偏移
    pub imm: i64,
}

const FORM: Form = Form { op: "riscv.c_fsw", rvc: Rvc::Fsw };

impl From<Fields> for CFsw {
    fn from(f: Fields) -> Self {
        Self { data: f.srcs.first().copied().unwrap_or_default(), rs1: f.srcs.get(1).copied().unwrap_or_default(), imm: f.imm }
    }
}

impl CFsw {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.data, self.rs1], rd: None, imm: self.imm }
    }
}

impl<'a> Op<'a> for CFsw {
    const NAME: &str = "c_fsw";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CFsw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CFsw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CFsw {
    const MNEMONICS: &'static [&'static str] = &["c.fsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CFsw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CFsw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CFsw {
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
        check_c::<CFsw>(&[("c.fsw fa0, 8(a1)", &[0x88, 0xE5])]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for CFsw {}
/// 写 rs1 + imm 处 4 字节
impl crate::MemAccess for CFsw {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm, ..crate::Access::write(self.rs1, crate::AccessSize::Fixed(Some(4))) }])
    }
}
