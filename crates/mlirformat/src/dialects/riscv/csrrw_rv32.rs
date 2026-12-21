//! `riscv.csrrw_rv32`：CSRRW（Zicsr 扩展，RV32：另认 RV32 独有的 CSR 名），`csrrw rd, csr, rs1`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::csr::Csr;
use super::reg::Gpr;
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// CSRRW：读出旧值写入 rs1
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CsrrwRv32 {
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
    op: "riscv.csrrw_rv32",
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
    rv32: true,
};

impl From<Fields> for CsrrwRv32 {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, csr: f.csr, frm: f.frm }
    }
}

impl CsrrwRv32 {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, csr: self.csr, frm: self.frm, ..Fields::default() }
    }
}

impl<'a> Op<'a> for CsrrwRv32 {
    const NAME: &str = "csrrw_rv32";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CsrrwRv32 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CsrrwRv32 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CsrrwRv32 {
    const MNEMONICS: &'static [&'static str] = &["csrrw", "fscsr", "fsrm", "fsflags", "csrw"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CsrrwRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CsrrwRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CsrrwRv32 {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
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
        check_asm_mc::<CsrrwRv32>(&[
            ("csrw mstatush, a1", 0x3105_9073),
            ("fsrm a1", 0x0025_9073),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CsrrwRv32>(&["csrw nosuch, a1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for CsrrwRv32 {}
impl crate::MemAccess for CsrrwRv32 {}
