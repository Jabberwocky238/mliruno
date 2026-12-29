//! `aarch64.csneg`：CSNEG（条件选择取负），`csneg <Rd>, <Rn>, <Rm>, <cond>`；别名 `cneg`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::condsel::{Fields, Form};
use super::reg::Gpr;
use super::reg::Nzcv;
use super::common::Cond;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// CSNEG：条件选择取负
#[mlir::op(
    "aarch64.csneg",
    format = "$rn `,` $rm `,` $flags `[` `cond` `=` $cond `]` attr-dict `:` type($rn) `,` type($rm) `,` type($flags) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 1 0 11010100 rm:5 cond:4 0 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Csneg {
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
    op: "aarch64.csneg",
    mnemonic: "csneg",
    kind: 3,
};

impl From<Fields> for Csneg {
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

impl Csneg {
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

impl<'a> AsmParse<'a> for Csneg {
    const MNEMONICS: &'static [&'static str] = &["csneg", "cneg"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csneg {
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
        check_asm_mc::<Csneg>(&[("csneg x21, x22, x23, vs", 0xDA97_66D5), ("cneg x24, x25, gt", 0xDA99_D738), ("cneg x26, xzr, hi", 0xDA9F_97FA)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csneg>(&["cneg x0, x1, al", "cset x0, eq"]);
    }
}
