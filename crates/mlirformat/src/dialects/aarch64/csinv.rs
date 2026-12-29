//! `aarch64.csinv`：CSINV（条件选择取反），`csinv <Rd>, <Rn>, <Rm>, <cond>`；别名 `csetm`、`cinv`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::condsel::{Fields, Form};
use super::reg::Gpr;
use super::reg::Nzcv;
use super::common::Cond;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// CSINV：条件选择取反
#[mlir::op(
    "aarch64.csinv",
    format = "$rn `,` $rm `,` $flags `[` `cond` `=` $cond `]` attr-dict `:` type($rn) `,` type($rm) `,` type($flags) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 1 0 11010100 rm:5 cond:4 0 0 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Csinv {
    /// 条件成立时取的 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 条件不成立时取的 Rm（编号 31 为零寄存器），先变换
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 读入的条件标志（`!aarch64.nzcv`）
    #[dtype(reg = Nzcv)]
    pub flags: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 条件编码 0..=15
    pub cond: Cond,
}

const FORM: Form = Form {
    op: "aarch64.csinv",
    mnemonic: "csinv",
    kind: 2,
};

impl From<Fields> for Csinv {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            flags: f.flags,
            rd: f.rd,
            cond: Cond(f.cond), ..Self::default()
        }
    }
}

impl Csinv {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            flags: self.flags,
            rd: self.rd,
            cond: self.cond.0,
        }
    }
}

impl<'a> AsmParse<'a> for Csinv {
    const MNEMONICS: &'static [&'static str] = &["csinv", "csetm", "cinv"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csinv {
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
        check_asm_mc::<Csinv>(&[("csinv x15, x16, x17, hs", 0xDA91_220F), ("csetm w18, pl", 0x5A9F_43F2), ("cinv x19, x20, le", 0xDA94_C293)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csinv>(&["csetm x0, nv"]);
    }
}
