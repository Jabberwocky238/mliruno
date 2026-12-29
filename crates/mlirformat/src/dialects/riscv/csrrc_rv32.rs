//! `riscv.csrrc_rv32`：CSRRC（Zicsr 扩展，RV32：另认 RV32 独有的 CSR 名），`csrrc rd, csr, rs1`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::csr::Csr;
use super::reg::{Frm, Gpr};
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// CSRRC：读出旧值并清掉 rs1 中为 1 的位
#[mlir::op(
    "riscv.csrrc_rv32",
    format = "$rs1 ` ` `[` `csr` `=` $csr `]` attr-dict `:` type($rs1) `->` type($rd) (`,` type($frm)^)?",
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct CsrrcRv32 {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器（读出的旧值）
    #[dtype]
    pub rd: Gpr,
    /// 控制状态寄存器
    pub csr: Csr,
    /// 隐式写 `frm`（写 `frm` / `fcsr` 时；多一个 `!riscv.frm` 结果，见 `zicsr.rs`）
    #[dtype]
    pub frm: Option<Frm>,
}

const FORM: Form = Form {
    op: "riscv.csrrc_rv32",
    mnemonic: "csrrc",
    funct3: 3,
    aliases: &[
        Alias::new("csrc", None, false, true),
    ],
    rv32: true,
};

impl From<Fields> for CsrrcRv32 {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, csr: f.csr, frm: f.frm.then_some(Frm), ..Self::default() }
    }
}

impl CsrrcRv32 {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, csr: self.csr, frm: self.frm.is_some(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for CsrrcRv32 {
    const MNEMONICS: &'static [&'static str] = &["csrrc", "csrc"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CsrrcRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CsrrcRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CsrrcRv32 {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<CsrrcRv32>(&[
            ("csrrc a0, mstatush, a1", 0x3105_B573),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CsrrcRv32>(&["csrc mstatush"]);
    }
}