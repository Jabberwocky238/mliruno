//! `aarch64.fcvtnu`：FCVTNU，`fcvtnu <Rd>, <Rn>`（浮点转无符号整数（最近，偶数优先））。
//!
//! 编码与共用实现见 `fpint.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpint::{Fields, Form};
use super::reg::FpSize;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVTNU：浮点转无符号整数（最近，偶数优先）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fcvtnu {
    /// 源 Rn（浮点寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 源的宽度（h / s / d）
    pub from: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcvtnu", mnemonic: "fcvtnu", opcode: 1, fmov: false };

impl From<Fields> for Fcvtnu {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, from: f.from }
    }
}

impl Fcvtnu {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, from: self.from }
    }
}

impl<'a> Op<'a> for Fcvtnu {
    const NAME: &str = "fcvtnu";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fcvtnu {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fcvtnu {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fcvtnu {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fcvtnu {
    const MNEMONICS: &'static [&'static str] = &["fcvtnu"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcvtnu {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcvtnu {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcvtnu {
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
        check_asm_mc::<Fcvtnu>(&[
            ("fcvtnu x0, d1", 0x9E61_0020),
            ("fcvtnu w3, s4", 0x1E21_0083),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcvtnu>(&["fcvtnu x0, q1", "fcvtnu sp, d1", "fcvtnu x0, x1"]);
    }
}
