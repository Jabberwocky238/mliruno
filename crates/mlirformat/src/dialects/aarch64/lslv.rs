//! `aarch64.lslv`：LSLV（可变逻辑左移），`lslv <Rd>, <Rn>, <Rm>`；首选写法 `lsl`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::reg::Gpr;
use super::twosrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// LSLV：可变逻辑左移
#[mlir::op(
    "aarch64.lslv",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0011010110 rm:5 001000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Lslv {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form {
    op: "aarch64.lslv",
    mnemonic: "lslv",
    alias: Some("lsl"),
};

impl From<Fields> for Lslv {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, rd: f.rd, ..Self::default() }
    }
}

impl Lslv {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rd: self.rd,
        }
    }
}

impl<'a> AsmParse<'a> for Lslv {
    const MNEMONICS: &'static [&'static str] = &["lslv", "lsl"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Lslv {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Lslv>(&[("lsl x6, x7, x8", 0x9AC8_20E6)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Lslv>(&["lsl x0, x1, w2"]);
    }
}
