//! `riscv.csrrsi`：CSRRSI（Zicsr 扩展），`csrrsi rd, csr, uimm`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::csr::Csr;
use super::reg::{Frm, Gpr};
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, UImm};

/// CSRRSI：读出旧值并置位 5 位立即数中为 1 的位
#[mlir::op(
    "riscv.csrrsi",
    format = "` ` `[` `csr` `=` $csr `,` `uimm` `=` $uimm `]` attr-dict `:` `->` type($rd) (`,` type($frm)^)?",
    asm_names = super::common::unnamed
)]
#[derive(PartialEq)]
pub struct Csrrsi {
    /// 结果 rd 的寄存器（读出的旧值）
    #[dtype]
    pub rd: Gpr,
    /// 控制状态寄存器
    pub csr: Csr,
    /// 5 位无符号立即数
    pub uimm: UImm<5>,
    /// 隐式写 `frm`（写 `frm` / `fcsr` 时；多一个 `!riscv.frm` 结果，见 `zicsr.rs`）
    #[dtype]
    pub frm: Option<Frm>,
}

const FORM: Form = Form {
    op: "riscv.csrrsi",
    mnemonic: "csrrsi",
    funct3: 6,
    aliases: &[
        Alias::new("csrsi", None, false, true),
    ],
    rv32: false,
};

impl From<Fields> for Csrrsi {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, csr: f.csr, uimm: UImm(u32::from(f.uimm)), frm: f.frm.then_some(Frm), ..Self::default() }
    }
}

impl Csrrsi {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, csr: self.csr, uimm: self.uimm.0 as u8, frm: self.frm.is_some(), ..Fields::default() }
    }
}

impl<'a> AsmParse<'a> for Csrrsi {
    const MNEMONICS: &'static [&'static str] = &["csrrsi", "csrsi"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csrrsi {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Csrrsi {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Csrrsi {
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
        check_asm_mc::<Csrrsi>(&[
            ("csrrsi a0, mstatus, 8", 0x3004_6573),
            ("csrsi mstatus, 8", 0x3004_6073),
            ("csrrsi a0, frm, 1", 0x0020_E573),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csrrsi>(&["csrsi mstatus, 32"]);
    }
}