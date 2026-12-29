//! `aarch64.csinc`：CSINC（条件选择加一），`csinc <Rd>, <Rn>, <Rm>, <cond>`；别名 `cset`、`cinc`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::condsel::{Fields, Form};
use super::reg::Gpr;
use super::reg::Nzcv;
use super::common::Cond;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// CSINC：条件选择加一
#[mlir::op(
    "aarch64.csinc",
    format = "$rn `,` $rm `,` $flags `[` `cond` `=` $cond `]` attr-dict `:` type($rn) `,` type($rm) `,` type($flags) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0 0 11010100 rm:5 cond:4 0 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Csinc {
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
    op: "aarch64.csinc",
    mnemonic: "csinc",
    kind: 1,
};

impl From<Fields> for Csinc {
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

impl Csinc {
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

impl<'a> AsmParse<'a> for Csinc {
    const MNEMONICS: &'static [&'static str] = &["csinc", "cset", "cinc"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Csinc {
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
        check_asm_mc::<Csinc>(&[
            ("csinc x6, x7, x8, ne", 0x9A88_14E6),
            ("cset x9, ne", 0x9A9F_07E9),
            ("cinc w10, w11, ge", 0x1A8B_B56A),
            ("csinc x12, x13, x13, al", 0x9A8D_E5AC),
            ("csinc x14, xzr, xzr, nv", 0x9A9F_F7EE),
            ("cinc x0, x1, ls", 0x9A81_8420),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csinc>(&["cset x0, al", "cinc x0, x1, nv"]);
    }
}
