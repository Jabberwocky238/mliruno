//! `aarch64.rorv`：RORV（可变循环右移），`rorv <Rd>, <Rn>, <Rm>`；首选写法 `ror`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::reg::Gpr;
use super::twosrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// RORV：可变循环右移
#[mlir::op(
    "aarch64.rorv",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0011010110 rm:5 001011 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rorv {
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
    op: "aarch64.rorv",
    mnemonic: "rorv",
    alias: Some("ror"),
};

impl From<Fields> for Rorv {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn, rm: f.rm, rd: f.rd, ..Self::default() }
    }
}

impl Rorv {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            rd: self.rd,
        }
    }
}

impl<'a> AsmParse<'a> for Rorv {
    const MNEMONICS: &'static [&'static str] = &["rorv", "ror"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Rorv {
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
        check_asm_mc::<Rorv>(&[("ror w15, w16, w17", 0x1AD1_2E0F)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rorv>(&["ror w0, w1, #1"]);
    }
}
