//! `aarch64.msr`：MSR（寄存器），`msr <sysreg>, <Xt>`（`NZCV` 写条件标志）。
//!
//! 编码与共用实现见 `sysreg.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::sysreg::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MSR (register)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Msr {
    /// 写入的值（x，编号 31 为零寄存器）
    pub rt: ValueId,
    /// 16 位系统寄存器编号（op0:op1:CRn:CRm:op2）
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

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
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
        let mut ssa = crate::SsaCfg::new(&ctx);
        let top = ssa.top();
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

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Msr {}
impl crate::MemAccess for Msr {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::volatile_write())
    }
}
