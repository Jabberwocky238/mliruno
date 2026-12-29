//! `aarch64.msub`：MSUB（乘减），`msub <Rd>, <Rn>, <Rm>, <Ra>`；别名 `mneg`（Ra 为零寄存器）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::reg::Gpr;
use super::threesrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// MSUB：乘减
#[mlir::op(
    "aarch64.msub",
    format = "$rn `,` $rm `,` $ra attr-dict `:` type($rn) `,` type($rm) `,` type($ra) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide,ra.wide}:1 0011011 000 rm:5 1 ra:5 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Msub {
    /// 被乘数 Rn
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 乘数 Rm
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 累加数 Ra（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub ra: ValueId,
    /// 结果 Rd 的寄存器
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form {
    op: "aarch64.msub",
    mnemonic: "msub",
    alias: Some("mneg"),
    op31: 0,
};

impl From<Fields> for Msub {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd, ..Self::default()
        }
    }
}

impl Msub {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd,
        }
    }
}

impl<'a> AsmParse<'a> for Msub {
    const MNEMONICS: &'static [&'static str] = &["msub", "mneg"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Msub {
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
        check_asm_mc::<Msub>(&[("msub x7, x8, x9, x10", 0x9B09_A907), ("mneg w11, w12, w13", 0x1B0D_FD8B)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Msub>(&["msub w0, w1, w2, x3"]);
    }
}
