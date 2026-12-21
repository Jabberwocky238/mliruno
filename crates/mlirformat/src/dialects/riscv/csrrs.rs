//! `riscv.csrrs`：CSRRS（Zicsr 扩展），`csrrs rd, csr, rs1`。
//!
//! 编码、别名与共用实现见 `zicsr.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::csr::Csr;
use super::reg::Gpr;
use super::zicsr::{Alias, Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// CSRRS：读出旧值并置位 rs1 中为 1 的位
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Csrrs {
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
    op: "riscv.csrrs",
    mnemonic: "csrrs",
    funct3: 2,
    aliases: &[
        Alias::new("frcsr", Some(Csr::FCSR), true, false),
        Alias::new("frrm", Some(Csr::FRM), true, false),
        Alias::new("frflags", Some(Csr::FFLAGS), true, false),
        Alias::new("rdcycle", Some(Csr::CYCLE), true, false),
        Alias::new("rdtime", Some(Csr::TIME), true, false),
        Alias::new("rdinstret", Some(Csr::INSTRET), true, false),
        Alias::new("csrr", None, true, false),
        Alias::new("csrs", None, false, true),
    ],
    rv32: false,
};

impl From<Fields> for Csrrs {
    fn from(f: Fields) -> Self {
        Self { rs1: f.rs1, rd: f.rd, csr: f.csr, frm: f.frm }
    }
}

impl Csrrs {
    fn fields(&self) -> Fields {
        Fields { rs1: self.rs1, rd: self.rd, csr: self.csr, frm: self.frm, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Csrrs {
    const NAME: &str = "csrrs";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Csrrs {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Csrrs {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Csrrs {
    const MNEMONICS: &'static [&'static str] = &["csrrs", "frcsr", "frrm", "frflags", "rdcycle", "rdtime", "rdinstret", "csrr", "csrs"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csrrs {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Csrrs {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Csrrs {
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
        check_asm_mc::<Csrrs>(&[
            ("csrr a0, mstatus", 0x3000_2573),
            ("frcsr a0", 0x0030_2573),
            ("frrm a0", 0x0020_2573),
            ("frflags a0", 0x0010_2573),
            ("rdcycle a0", 0xC000_2573),
            ("rdtime a0", 0xC010_2573),
            ("rdinstret a0", 0xC020_2573),
            ("csrs mstatus, a1", 0x3005_A073),
            ("csrrs a0, mstatus, a1", 0x3005_A573),
            ("csrr zero, mstatus", 0x3000_2073),
            ("rdcycle zero", 0xC000_2073),
            ("csrs frm, a1", 0x0025_A073),
            ("csrr a0, 1984", 0x7C00_2573),
            ("csrr a0, 4095", 0xFFF0_2573),
            ("csrr a0, mhartid", 0xF140_2573),
            ("csrrs a0, cycle, a1", 0xC005_A573),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csrrs>(&["csrr a0", "frcsr a0, a1", "csrr a0, cycleh", "rdcycleh a0"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Csrrs {}
/// CSR 读写算易变状态（计数器每次读都不同；其余 CSR 也可能被别处改写）：总读；rs1 不是 `zero`（或带 `frm`）时还置位写
impl crate::MemAccess for Csrrs {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, ssa: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        let mut out = alloc::vec![crate::Access::read_any(crate::AccessResource::Volatile)];
        if Gpr::try_from(ssa.value(self.rs1).ty()).ok() != Some(Gpr::ZERO) || self.frm {
            out.push(crate::Access::write_any(crate::AccessResource::Volatile));
        }
        Some(out)
    }
}
