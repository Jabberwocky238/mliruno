//! `aarch64.umsubl`：UMSUBL（无符号长乘减），`umsubl <Rd>, <Rn>, <Rm>, <Ra>`；别名 `umnegl`（Ra 为零寄存器）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::threesrc::{Fields, Form};
use super::reg::{GprW, GprX};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// UMSUBL：无符号长乘减
#[mlir::op(
    "aarch64.umsubl",
    format = "$rn `,` $rm `,` $ra attr-dict `:` type($rn) `,` type($rm) `,` type($ra) `->` type($rd)",
    mcfmt = "1 0011011 101 rm:5 1 ra:5 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Umsubl {
    /// 被乘数 Rn（W）
    #[dtype(reg = GprW)]
    pub rn: ValueId,
    /// 乘数 Rm（W）
    #[dtype(reg = GprW)]
    pub rm: ValueId,
    /// 累加数 Ra（编号 31 为零寄存器）
    #[dtype(reg = GprX)]
    pub ra: ValueId,
    /// 结果 Rd 的寄存器（只有 X）
    #[dtype]
    pub rd: GprX,
}

const FORM: Form = Form {
    op: "aarch64.umsubl",
    mnemonic: "umsubl",
    alias: Some("umnegl"),
    op31: 5,
};

impl From<Fields> for Umsubl {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd.into(), ..Self::default()
        }
    }
}

impl Umsubl {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd.into(),
        }
    }
}

impl<'a> AsmParse<'a> for Umsubl {
    const MNEMONICS: &'static [&'static str] = &["umsubl", "umnegl"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Umsubl {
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
        check_asm_mc::<Umsubl>(&[("umsubl x7, w8, w9, x10", 0x9BA9_A907), ("umnegl x11, w12, w13", 0x9BAD_FD8B)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Umsubl>(&["umnegl x0, x1, x2"]);
    }
}
