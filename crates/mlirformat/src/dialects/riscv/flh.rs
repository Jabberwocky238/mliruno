//! `riscv.flh`：FLH（Zfh 扩展），`flh rd, offset(rs1)`（数据在浮点寄存器）。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::reg::Fpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FLH：取半精度
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Flh {
    /// 基址 rs1
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    pub rd: Fpr,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
}

const FORM: Form = Form { op: "riscv.flh", mnemonic: "flh", funct3: 1, store: false, fp: true, rvc: &[] };

impl From<Fields<Fpr>> for Flh {
    fn from(f: Fields<Fpr>) -> Self {
        Self { rs1: f.rs1, rd: f.rd, offset: f.offset }
    }
}

impl Flh {
    fn fields(&self) -> Fields<Fpr> {
        Fields { rs1: self.rs1, rd: self.rd, offset: self.offset.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Flh {
    const NAME: &str = "flh";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Flh {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Flh {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Flh {
    const MNEMONICS: &'static [&'static str] = &["flh"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Flh {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Flh {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Flh {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Flh>(&[
            ("flh fa0, 8(a1)", 0x0085_9507),
            ("flh fs0, -16(sp)", 0xFF01_1407),
            ("flh ft11, -2048(a0)", 0x8005_1F87),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Flh>(&["flh fa0, 2048(a1)", "flh a0, 0(a1)"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Flh {}
impl crate::MemAccess for Flh {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![FORM.access(self.rs1, &self.offset)])
    }
}
