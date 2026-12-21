//! `riscv.csrrwi`：CSRRWI（Zicsr 扩展），`csrrwi rd, csr, uimm`。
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
pub struct Csrrwi {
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
    op: "riscv.csrrwi",
    mnemonic: "csrrwi",
    funct3: 5,
    aliases: &[
        Alias::new("fsrmi", Some(Csr::FRM), false, true),
        Alias::new("fsrmi", Some(Csr::FRM), true, true),
        Alias::new("fsflagsi", Some(Csr::FFLAGS), false, true),
        Alias::new("fsflagsi", Some(Csr::FFLAGS), true, true),
        Alias::new("csrwi", None, false, true),
    ],
    rv32: false,
};

impl From<Fields> for Csrrwi {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, csr: f.csr, uimm: UImm(u32::from(f.uimm)), frm: f.frm }
    }
}

impl Csrrwi {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, csr: self.csr, uimm: self.uimm.0 as u8, frm: self.frm, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Csrrwi {
    const NAME: &str = "csrrwi";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Csrrwi {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Csrrwi {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Csrrwi {
    const MNEMONICS: &'static [&'static str] = &["csrrwi", "fsrmi", "fsflagsi", "csrwi"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csrrwi {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Csrrwi {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Csrrwi {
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
        check_asm_mc::<Csrrwi>(&[
            ("csrrwi a0, mstatus, 5", 0x3002_D573),
            ("csrwi mstatus, 5", 0x3002_D073),
            ("fsrmi a0, 3", 0x0021_D573),
            ("fsrmi 3", 0x0021_D073),
            ("fsflagsi a0, 3", 0x0011_D573),
            ("fsflagsi 3", 0x0011_D073),
            ("csrrwi a0, fcsr, 1", 0x0030_D573),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csrrwi>(&["csrrwi a0, mstatus, 32", "csrrwi a0, mstatus, a1", "fsrmi -1"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Csrrwi {}
impl crate::MemAccess for Csrrwi {}
