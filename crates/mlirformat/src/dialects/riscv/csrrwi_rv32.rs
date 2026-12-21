//! `riscv.csrrwi_rv32`：CSRRWI（Zicsr 扩展，RV32：另认 RV32 独有的 CSR 名），`csrrwi rd, csr, uimm`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState};

use super::csr::Csr;
use super::reg::Gpr;
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg, UImm};

/// CSRRWI：读出旧值写入 5 位立即数
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CsrrwiRv32 {
    /// 结果 rd 的寄存器（读出的旧值）
    pub rd: Gpr,
    /// 控制状态寄存器
    pub csr: Csr,
    /// 5 位无符号立即数
    pub uimm: UImm<5>,
    /// 隐式写 `frm`（写 `frm` / `fcsr` 时；多一个 `!riscv.frm` 结果，见 `zicsr.rs`）
    pub frm: bool,
}

const FORM: Form = Form {
    op: "riscv.csrrwi_rv32",
    mnemonic: "csrrwi",
    funct3: 5,
    aliases: &[
        Alias::new("fsrmi", Some(Csr::FRM), false, true),
        Alias::new("fsrmi", Some(Csr::FRM), true, true),
        Alias::new("fsflagsi", Some(Csr::FFLAGS), false, true),
        Alias::new("fsflagsi", Some(Csr::FFLAGS), true, true),
        Alias::new("csrwi", None, false, true),
    ],
    rv32: true,
};

impl From<Fields> for CsrrwiRv32 {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, csr: f.csr, uimm: UImm(u32::from(f.uimm)), frm: f.frm }
    }
}

impl CsrrwiRv32 {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, csr: self.csr, uimm: self.uimm.0 as u8, frm: self.frm, ..Fields::default() }
    }
}

impl<'a> Op<'a> for CsrrwiRv32 {
    const NAME: &str = "csrrwi_rv32";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for CsrrwiRv32 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for CsrrwiRv32 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for CsrrwiRv32 {
    const MNEMONICS: &'static [&'static str] = &["csrrwi", "fsrmi", "fsflagsi", "csrwi"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CsrrwiRv32 {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CsrrwiRv32 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CsrrwiRv32 {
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
        check_asm_mc::<CsrrwiRv32>(&[
            ("csrrwi a0, mstatush, 5", 0x3102_D573),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CsrrwiRv32>(&["csrwi mstatush, 32"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for CsrrwiRv32 {}
impl crate::MemAccess for CsrrwiRv32 {}
