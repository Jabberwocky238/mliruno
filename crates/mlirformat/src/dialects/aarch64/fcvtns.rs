//! `aarch64.fcvtns`：FCVTNS，`fcvtns <Rd>, <Rn>`（浮点转有符号整数（最近，偶数优先））。
//!
//! 编码与共用实现见 `fpint.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpint::{Fields, Form};
use super::reg::FpSize;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVTNS：浮点转有符号整数（最近，偶数优先）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fcvtns {
    /// 源 Rn（浮点寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 源的宽度（h / s / d）
    pub from: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcvtns", mnemonic: "fcvtns", opcode: 0, fmov: false };

impl From<Fields> for Fcvtns {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, from: f.from }
    }
}

impl Fcvtns {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, from: self.from }
    }
}

impl<'a> Op<'a> for Fcvtns {
    const NAME: &str = "fcvtns";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fcvtns {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fcvtns {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fcvtns {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fcvtns {
    const MNEMONICS: &'static [&'static str] = &["fcvtns"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcvtns {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcvtns {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcvtns {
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
        check_asm_mc::<Fcvtns>(&[
            ("fcvtns w0, s1", 0x1E20_0020),
            ("fcvtns x0, h1", 0x9EE0_0020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcvtns>(&["fcvtns x0, q1", "fcvtns sp, d1", "fcvtns x0, x1"]);
    }
}
