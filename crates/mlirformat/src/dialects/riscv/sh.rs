//! `riscv.sh`：SH，`sh rs2, offset(rs1)`。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SH：存半字
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sh {
    /// 存的数据 rs2
    pub data: ValueId,
    /// 基址 rs1
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
}

const FORM: Form = Form { op: "riscv.sh", mnemonic: "sh", funct3: 1, store: true, fp: false, rvc: &[] };

impl From<Fields> for Sh {
    fn from(f: Fields) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset }
    }
}

impl Sh {
    fn fields(&self) -> Fields {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Sh {
    const NAME: &str = "sh";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Sh {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Sh {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Sh {
    const MNEMONICS: &'static [&'static str] = &["sh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sh {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Sh {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Sh {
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
        check_asm_mc::<Sh>(&[
            ("sh a0, -2(sp)", 0xFEA1_1F23),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sh>(&["sh a0, -2049(a1)"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Sh {}
impl crate::MemAccess for Sh {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![FORM.access(self.rs1, &self.offset)])
    }
}
