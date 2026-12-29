//! `aarch64.mrs`：MRS，`mrs <Xt>, <sysreg>`（`NZCV` 读条件标志）。
//!
//! 编码与共用实现见 `sysreg.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::sysreg::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};
use crate::traits::{Checked, Encodable};

/// MRS
#[mlir::op(
    "aarch64.mrs",
    format = "($flags^)? ` ` `[` `sysreg` `=` $sysreg `]` attr-dict `:` (type($flags)^)? `->` type($rd)",
    traits(CustomMemAccess, Fits())
)]
#[derive(PartialEq)]
pub struct Mrs {
    /// 结果寄存器（x，编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 读 `NZCV` 时的条件标志（其他系统寄存器不用）
    #[dtype(reg = Nzcv, when = sysreg)]
    pub flags: Option<ValueId>,
    /// 16 位系统寄存器编号（op0:op1:CRn:CRm:op2）
    pub sysreg: u16,
}

const FORM: Form = Form { op: "aarch64.mrs", mnemonic: "mrs", read: true };

impl From<Fields> for Mrs {
    fn from(f: Fields) -> Self {
        Self { rd: f.rd, flags: f.flags, sysreg: f.sysreg, ..Self::default() }
    }
}

impl Mrs {
    fn fields(&self) -> Fields {
        Fields { rd: self.rd, flags: self.flags, sysreg: self.sysreg, ..Fields::default() }
    }
}

/// 字段放得进编码（同汇编、机器码输出前的检查）
type Fits = Encodable<Mrs>;

impl Checked for Mrs {
    fn checked(&self) -> Result<(), String> {
        FORM.encodable(&self.fields())
    }
}

impl<'a> AsmParse<'a> for Mrs {
    const MNEMONICS: &'static [&'static str] = &["mrs"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Mrs {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Mrs {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Mrs {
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
impl crate::MemAccess for Mrs {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(super::effects::volatile_read())
    }
}
