//! `aarch64.smaddl`：SMADDL（有符号长乘加），`smaddl <Rd>, <Rn>, <Rm>, <Ra>`；别名 `smull`（Ra 为零寄存器）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::threesrc::{Fields, Form};
use super::reg::{GprW, GprX};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// SMADDL：有符号长乘加
#[mlir::op(
    "aarch64.smaddl",
    format = "$rn `,` $rm `,` $ra attr-dict `:` type($rn) `,` type($rm) `,` type($ra) `->` type($rd)",
    mcfmt = "1 0011011 001 rm:5 0 ra:5 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Smaddl {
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
    op: "aarch64.smaddl",
    mnemonic: "smaddl",
    alias: Some("smull"),
    op31: 1,
};

impl From<Fields> for Smaddl {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd.into(), ..Self::default()
        }
    }
}

impl Smaddl {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd.into(),
        }
    }
}

impl<'a> AsmParse<'a> for Smaddl {
    const MNEMONICS: &'static [&'static str] = &["smaddl", "smull"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Smaddl {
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
        check_asm_mc::<Smaddl>(&[("smaddl x14, w15, w16, x17", 0x9B30_45EE), ("smull x18, w19, w20", 0x9B34_7E72)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Smaddl>(&["smaddl w0, w1, w2, w3", "smull x0, x1, x2"]);
    }
}
