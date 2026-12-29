//! `riscv.fsq`：FSQ（Q 扩展），`fsq rs2, offset(rs1)`（数据在浮点寄存器）。
//!
//! 编码与共用实现见 `ldst.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::ldst::{Fields, Form};
use super::reg::Fpr;
use super::symbol::Lo12;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// FSQ：存四精度
#[mlir::op(
    "riscv.fsq",
    format = "$data `,` $rs1 `` $offset (`(` $pair^ `)`)? attr-dict `:` type($data) `,` type($rs1) (`,` type($pair)^)? `->` `(` `)`"
)]
#[derive(PartialEq)]
pub struct Fsq {
    /// 存的数据 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub data: ValueId,
    /// 基址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 12 位有符号偏移，或 `%lo(..)` 符号
    pub offset: Lo12,
    /// `%pcrel_lo` 配对的 `auipc` 的结果（`offset` 为 [`Lo12::PcrelLo`] 时才有）
    #[dtype(reg = Gpr, when = offset)]
    pub pair: Option<ValueId>,
}

const FORM: Form = Form { op: "riscv.fsq", mnemonic: "fsq", funct3: 4, store: true, fp: true };

impl From<Fields<Fpr>> for Fsq {
    fn from(f: Fields<Fpr>) -> Self {
        Self { data: f.data, rs1: f.rs1, offset: f.offset, pair: f.pair, ..Self::default() }
    }
}

impl Fsq {
    fn fields(&self) -> Fields<Fpr> {
        Fields { data: self.data, rs1: self.rs1, offset: self.offset.clone(), pair: self.pair, ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Fsq {
    const MNEMONICS: &'static [&'static str] = &["fsq"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fsq {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa, p)
    }
}

impl<'a> MCParse<'a> for Fsq {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fsq {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fsq>(&[
            ("fsq fa0, 8(a1)", 0x00A5_C427),
            ("fsq fa0, -2048(a1)", 0x80A5_C027),
            ("fsq ft0, 0(sp)", 0x0001_4027),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fsq>(&["fsq fa0, 2048(a1)", "fsq a0, 0(a1)"]);
    }
}
