//! `riscv.fsw`：FSW，`fsw rs2, offset(rs1)`（数据在浮点寄存器）。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::ldst::{Fields, Form};
use super::reg::Fpr;
use super::rvc::Rvc;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FSW：存单精度
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fsw {
    /// 存的数据 rs2（浮点寄存器）
    pub data: ValueId,
    /// 基址 rs1
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
}

const FORM: Form = Form { op: "riscv.fsw", mnemonic: "fsw", funct3: 2, store: true, fp: true, rvc: &[Rvc::Fsw, Rvc::Fswsp] };

impl From<Fields<Fpr>> for Fsw {
    fn from(f: Fields<Fpr>) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset }
    }
}

impl Fsw {
    fn fields(&self) -> Fields<Fpr> {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Fsw {
    const NAME: &str = "fsw";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fsw {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fsw {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fsw {
    const MNEMONICS: &'static [&'static str] = &["fsw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fsw {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Fsw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fsw {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc_rv32, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fsw>(&[
            ("fsw fa0, 8(a1)", 0x00A5_A427),
            ("fsw fs0, -16(sp)", 0xFE81_2827),
            ("fsw ft11, -2048(a0)", 0x81F5_2027),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fsw>(&["fsw a0, 8(a1)", "fsw fa0, 2048(a1)"]);
    }

    /// C 扩展（RV32）：参考编码来自 llvm-mc -triple=riscv32 -mattr=+c,+f -show-encoding
    #[test]
    fn compressed_rv32() {
        check_rvc_rv32::<Fsw>(&[
            ("fsw fa0, 8(a1)", &[0x88, 0xE5]),
            ("fsw fa0, 8(sp)", &[0x2A, 0xE4]),
            ("fsw ft0, 8(a1)", &[0x27, 0xA4, 0x05, 0x00]),
        ]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Fsw {}
impl crate::MemAccess for Fsw {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![FORM.access(self.rs1, &self.offset)])
    }
}
