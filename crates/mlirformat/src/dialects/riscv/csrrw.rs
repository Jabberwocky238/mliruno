//! `riscv.csrrw`：CSRRW（Zicsr 扩展），`csrrw rd, csr, rs1`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::csr::Csr;
use super::reg::{Frm, Gpr};
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// CSRRW：读出旧值写入 rs1
#[mlir::op(
    "riscv.csrrw",
    format = "$rs1 ` ` `[` `csr` `=` $csr `]` attr-dict `:` type($rs1) `->` type($rd) (`,` type($frm)^)?",
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct Csrrw {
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
    op: "riscv.csrrw",
    mnemonic: "csrrw",
    funct3: 1,
    aliases: &[
        Alias::new("fscsr", Some(Csr::FCSR), false, true),
        Alias::new("fscsr", Some(Csr::FCSR), true, true),
        Alias::new("fsrm", Some(Csr::FRM), false, true),
        Alias::new("fsrm", Some(Csr::FRM), true, true),
        Alias::new("fsflags", Some(Csr::FFLAGS), false, true),
        Alias::new("fsflags", Some(Csr::FFLAGS), true, true),
        Alias::new("csrw", None, false, true),
    ],
    rv32: false,
};

impl From<Fields> for Csrrw {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, csr: f.csr, frm: f.frm.then_some(Frm), ..Self::default() }
    }
}

impl Csrrw {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, csr: self.csr, frm: self.frm.is_some(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Csrrw {
    const MNEMONICS: &'static [&'static str] = &["csrrw", "fscsr", "fsrm", "fsflags", "csrw"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csrrw {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Csrrw {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Csrrw {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+f -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Csrrw>(&[
            ("csrrw a0, mstatus, a1", 0x3005_9573),
            ("csrw mstatus, a1", 0x3005_9073),
            ("fscsr a0, a1", 0x0035_9573),
            ("fscsr a1", 0x0035_9073),
            ("fsrm a0, a1", 0x0025_9573),
            ("fsrm a1", 0x0025_9073),
            ("fsflags a0, a1", 0x0015_9573),
            ("fsflags a1", 0x0015_9073),
            ("csrw cycle, a1", 0xC005_9073),
            ("csrrw a0, satp, a1", 0x1805_9573),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csrrw>(&["csrrw a0, mstatus", "csrrw a0, nosuch, a1", "csrrw a0, 4096, a1", "fscsr"]);
    }
}