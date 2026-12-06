//! `aarch64.msr`：MSR（寄存器），`msr <sysreg>, <Xt>`（`NZCV` 写条件标志）。
//!
//! 编码与共用实现见 `sysreg.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::sysreg::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MSR (register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Msr {
    /// 写入的值（x，编号 31 为零寄存器）
    pub rt: ValueId,
    /// 15 位系统寄存器编号（o0:op1:CRn:CRm:op2）
    pub sysreg: u16,
}

const FORM: Form = Form { op: "aarch64.msr", mnemonic: "msr", read: false };

impl From<Fields> for Msr {
    fn from(f: Fields) -> Self {
        Self { rt: f.rt, sysreg: f.sysreg }
    }
}

impl Msr {
    fn fields(&self) -> Fields {
        Fields { rt: self.rt, sysreg: self.sysreg, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Msr {
    const NAME: &str = "msr";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Msr {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Msr {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Msr {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Msr {
    const MNEMONICS: &'static [&'static str] = &["msr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Msr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Msr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Msr {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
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

    #[test]
    fn rejects() {
        rejects_asm::<Msr>(&["msr nzcv, w1", "msr foo, x1"]);
    }
}
