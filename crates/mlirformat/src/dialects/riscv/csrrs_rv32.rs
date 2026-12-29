//! `riscv.csrrs_rv32`：CSRRS（Zicsr 扩展，RV32：另认 RV32 独有的 CSR 名），`csrrs rd, csr, rs1`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::csr::Csr;
use super::reg::{Frm, Gpr, Reg};
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// CSRRS：读出旧值并置位 rs1 中为 1 的位
#[mlir::op(
    "riscv.csrrs_rv32",
    format = "$rs1 ` ` `[` `csr` `=` $csr `]` attr-dict `:` type($rs1) `->` type($rd) (`,` type($frm)^)?",
    traits(CustomMemAccess),
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct CsrrsRv32 {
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
    op: "riscv.csrrs_rv32",
    mnemonic: "csrrs",
    funct3: 2,
    aliases: &[
        Alias::new("frcsr", Some(Csr::FCSR), true, false),
        Alias::new("frrm", Some(Csr::FRM), true, false),
        Alias::new("frflags", Some(Csr::FFLAGS), true, false),
        Alias::new("rdcycle", Some(Csr::CYCLE), true, false),
        Alias::new("rdtime", Some(Csr::TIME), true, false),
        Alias::new("rdinstret", Some(Csr::INSTRET), true, false),
        Alias::new("rdcycleh", Some(Csr::CYCLEH), true, false),
        Alias::new("rdtimeh", Some(Csr::TIMEH), true, false),
        Alias::new("rdinstreth", Some(Csr::INSTRETH), true, false),
        Alias::new("csrr", None, true, false),
        Alias::new("csrs", None, false, true),
    ],
    rv32: true,
};

impl From<Fields> for CsrrsRv32 {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, csr: f.csr, frm: f.frm.then_some(Frm), ..Self::default() }
    }
}

impl CsrrsRv32 {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, csr: self.csr, frm: self.frm.is_some(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for CsrrsRv32 {
    const MNEMONICS: &'static [&'static str] = &["csrrs", "frcsr", "frrm", "frflags", "rdcycle", "rdtime", "rdinstret", "rdcycleh", "rdtimeh", "rdinstreth", "csrr", "csrs"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CsrrsRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CsrrsRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CsrrsRv32 {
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
        check_asm_mc::<CsrrsRv32>(&[
            ("rdcycleh a0", 0xC800_2573),
            ("rdtimeh a0", 0xC810_2573),
            ("rdinstreth a0", 0xC820_2573),
            ("csrr a0, mstatus", 0x3000_2573),
            ("rdcycle a0", 0xC000_2573),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CsrrsRv32>(&["rdcycleh"]);
    }
}
/// CSR 读写算易变状态（计数器每次读都不同；其余 CSR 也可能被别处改写）：总读；rs1 不是 `zero`（或带 `frm`）时还置位写
impl crate::MemAccess for CsrrsRv32 {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, ssa: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        let mut out = alloc::vec![crate::Access::read_any(crate::AccessResource::Volatile)];
        if Gpr::from_ty(ssa.cfg().interners(), ssa.value(self.rs1).ty()).ok() != Some(Gpr::ZERO) || self.frm.is_some() {
            out.push(crate::Access::write_any(crate::AccessResource::Volatile));
        }
        Some(out)
    }
}
