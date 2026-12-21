//! `riscv.amominu_w`：AMOMINU.W：原子无符号取小（32 位），rd 得旧值，`amominu.w rd, rs2, (rs1)`。
//!
//! 编码与共用实现见 `amo.rs`。

use alloc::string::String;

use mlircontext::{Context, Interners, Op, Operation, OperationState, ValueId};

use super::amo::{Fields, Form};
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// AMOMINU.W：原子无符号取小（32 位）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AmominuW {
    /// 数据 rs2
    pub rs2: ValueId,
    /// 地址 rs1
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    pub rd: Gpr,
    /// 获取定序（`.aq`）
    pub aq: bool,
    /// 释放定序（`.rl`）
    pub rl: bool,
}

const FORM: Form = Form { op: "riscv.amominu_w", mnemonic: "amominu.w", funct5: 0x18, double: false, lr: false };

impl From<Fields> for AmominuW {
    fn from(f: Fields) -> Self {
        Self { rs2: f.rs2, rs1: f.rs1, rd: f.rd, aq: f.aq, rl: f.rl }
    }
}

impl AmominuW {
    fn fields(&self) -> Fields {
        Fields { rs2: self.rs2, rs1: self.rs1, rd: self.rd, aq: self.aq, rl: self.rl }
    }
}

impl<'a> Op<'a> for AmominuW {
    const NAME: &str = "amominu_w";
    const DIALECT: &str = "riscv";

    fn state(&self, itn: &mlircontext::Interners) -> OperationState<'a> {
        FORM.state(&self.fields(), itn)
    }

    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()> {
        FORM.from_op(op, itn).map(Self::from)
    }
}

impl<'a> IRParse<'a> for AmominuW {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for AmominuW {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for AmominuW {
    const MNEMONICS: &'static [&'static str] = &["amominu.w", "amominu.w.aq", "amominu.w.rl", "amominu.w.aqrl"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for AmominuW {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for AmominuW {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for AmominuW {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<AmominuW>(&[
            ("amominu.w a0, a2, (a1)", 0xC0C5_A52F),
            ("amominu.w.aq a0, a2, (a1)", 0xC4C5_A52F),
            ("amominu.w.rl s1, s2, (s3)", 0xC329_A4AF),
            ("amominu.w.aqrl zero, t1, (t2)", 0xC663_A02F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<AmominuW>(&["amominu.w a0, a2, 4(a1)", "amominu.w fa0, a2, (a1)"]);
    }
}

/// 没有自己的约束（SPEC 6.4）
impl crate::IRVerify for AmominuW {}
impl crate::MemAccess for AmominuW {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(FORM.accesses(self.rs1))
    }
}
