//! `riscv.csrrc`：CSRRC（Zicsr 扩展），`csrrc rd, csr, rs1`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::csr::Csr;
use super::reg::Gpr;
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// CSRRC：读出旧值并清掉 rs1 中为 1 的位
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Csrrc {
    /// 源寄存器 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器（读出的旧值）
    pub rd: Gpr,
    /// 控制状态寄存器
    pub csr: Csr,
    /// 隐式写 `frm`（写 `frm` / `fcsr` 时；多一个 `!riscv.frm` 结果，见 `zicsr.rs`）
    pub frm: bool,
}

const FORM: Form = Form {
    op: "riscv.csrrc",
    mnemonic: "csrrc",
    funct3: 3,
    aliases: &[
        Alias::new("csrc", None, false, true),
    ],
    rv32: false,
};

impl From<Fields> for Csrrc {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, csr: f.csr, frm: f.frm }
    }
}

impl Csrrc {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, csr: self.csr, frm: self.frm, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Csrrc {
    const NAME: &str = "csrrc";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Csrrc {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Csrrc {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Csrrc {
    const MNEMONICS: &'static [&'static str] = &["csrrc", "csrc"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csrrc {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Csrrc {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Csrrc {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<Csrrc>(&[
            ("csrrc a0, mstatus, a1", 0x3005_B573),
            ("csrc mstatus, a1", 0x3005_B073),
            ("csrc fflags, a1", 0x0015_B073),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csrrc>(&["csrc mstatus"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Csrrc {}
impl crate::MemAccess for Csrrc {}
