//! `aarch64.mrs`：MRS，`mrs <Xt>, <sysreg>`（`NZCV` 读条件标志）。
//!
//! 编码与共用实现见 `sysreg.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::sysreg::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// MRS
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mrs {
    /// 结果寄存器（x，编号 31 为零寄存器）
    pub rd: Gpr,
    /// 读 `NZCV` 时的条件标志（其他系统寄存器不用）
    pub flags: ValueId,
    /// 16 位系统寄存器编号（op0:op1:CRn:CRm:op2）
    pub sysreg: u16,
}

const FORM: Form = Form { op: "aarch64.mrs", mnemonic: "mrs", read: true };

impl From<Fields> for Mrs {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, flags: f.flags, sysreg: f.sysreg }
    }
}

impl Mrs {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, flags: self.flags, sysreg: self.sysreg, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Mrs {
    const NAME: &str = "mrs";
    const DIALECT: &str = "aarch64";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Mrs {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Mrs {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Mrs {
    const MNEMONICS: &'static [&'static str] = &["mrs"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Mrs {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Mrs {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Mrs {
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
        check_asm_mc::<Mrs>(&[
            ("mrs x0, NZCV", 0xD53B_4200),
            ("mrs x2, FPCR", 0xD53B_4402),
            ("mrs x4, TPIDR_EL0", 0xD53B_D044),
            ("mrs x5, CNTVCT_EL0", 0xD53B_E045),
            ("mrs x6, S3_7_C15_C2_1", 0xD53F_F226),
            ("mrs x8, MIDR_EL1", 0xD538_0008),
            ("mrs x9, CTR_EL0", 0xD53B_0029),
            ("mrs x10, DCZID_EL0", 0xD53B_00EA),
            ("mrs x11, CNTFRQ_EL0", 0xD53B_E00B),
            ("mrs x1, ICC_APR_EL1", 0xD539_C001),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Mrs>(&["mrs w0, nzcv", "mrs x0, foo", "mrs x0, s4_0_c0_c0_0"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for Mrs {}
impl crate::MemAccess for Mrs {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::volatile_read())
    }
}
