//! `aarch64.fcvtps`：FCVTPS，`fcvtps <Rd>, <Rn>`（浮点转有符号整数（向正无穷））。
//!
//! 编码与共用实现见 `fpint.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, ValueId};

use super::fpint::{Fields, Form};
use super::reg::FpSize;
use super::reg::Gpr;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// FCVTPS：浮点转有符号整数（向正无穷）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fcvtps {
    /// 源 Rn（浮点寄存器）
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    pub rd: Gpr,
    /// 源的宽度（h / s / d）
    pub from: FpSize,
}

const FORM: Form = Form { op: "aarch64.fcvtps", mnemonic: "fcvtps", opcode: 8, fmov: false };

impl From<Fields> for Fcvtps {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rd: f.rd, from: f.from }
    }
}

impl Fcvtps {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn, rd: self.rd, from: self.from }
    }
}

impl<'a> Op<'a> for Fcvtps {
    const NAME: &str = "fcvtps";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Fcvtps {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Fcvtps {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Fcvtps {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Fcvtps {
    const MNEMONICS: &'static [&'static str] = &["fcvtps"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Fcvtps {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Fcvtps {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Fcvtps {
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
        check_asm_mc::<Fcvtps>(&[
            ("fcvtps w0, d1", 0x1E68_0020),
            ("fcvtps x2, s3", 0x9E28_0062),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcvtps>(&["fcvtps x0, q1", "fcvtps sp, d1", "fcvtps x0, x1"]);
    }
}
