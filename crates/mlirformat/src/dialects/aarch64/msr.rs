//! `aarch64.msr`：MSR（寄存器），`msr <sysreg>, <Xt>`（`NZCV` 写条件标志）。
//!
//! 编码与共用实现见 `sysreg.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::{Checked, Encodable};
use super::sysreg::{Fields, Form};
use super::reg::Nzcv;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// MSR (register)
#[mlir::op(
    "aarch64.msr",
    format = "$rt ` ` `[` `sysreg` `=` $sysreg `]` attr-dict `:` type($rt) (`->` type($nzcv)^)?",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct Msr {
    /// 写入的值（x，编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rt: ValueId,
    /// 16 位系统寄存器编号（op0:op1:CRn:CRm:op2）
    pub sysreg: u16,
    /// 写 `NZCV` 时新的条件标志
    #[dtype]
    pub nzcv: Option<Nzcv>,
}

const FORM: Form = Form { op: "aarch64.msr", mnemonic: "msr", read: false };

impl From<Fields> for Msr {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, sysreg: f.sysreg, nzcv: f.nzcv, ..Self::default() }
    }
}

impl Msr {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, sysreg: self.sysreg, nzcv: self.nzcv, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Msr>;

impl Checked for Msr {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Msr {
    const MNEMONICS: &'static [&'static str] = &["msr"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Msr {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Msr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Msr {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Msr>(&[
            ("msr NZCV, x1", 0xD51B_4201),
            ("msr FPSR, x3", 0xD51B_4423),
            ("msr S2_1_C3_C4_5, x7", 0xD511_34A7),
            ("msr TPIDR_EL0, xzr", 0xD51B_D05F),
        ]);
    }

    /// op0 为 0 / 1 的通用写法只能汇编（同 llvm-mc），不反汇编成 msr
    #[test]
    fn low_op0() {
        let ctx = mlircontext::Context::new();
        let mut cfg = mlircontext::ControlFlowGraph::new(&ctx);
        let mut ssa = mlircontext::StaticSingleAssignment::new(&mut cfg);
        let top = ssa.cfg().top();
        let mut p = AsmCursor::new("msr S0_0_C0_C0_0, x0", top);
        let t = Msr::asm_parse(&ctx, &mut ssa, &mut p).unwrap();
        assert_eq!(crate::dialects::aarch64::test_util::mc(&t, &ctx, &ssa).unwrap(), 0xD500_0000u32.to_le_bytes());
        let mut p = McCursor::new(&[0, 0, 0, 0xD5], top);
        assert!(Msr::mc_parse(&ctx, &mut ssa, &mut p).is_err());
    }

    #[test]
    fn rejects() {
        rejects_asm::<Msr>(&["msr nzcv, w1", "msr foo, x1"]);
    }
}
impl crate::MemAccess for Msr {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::volatile_write())
    }
}
