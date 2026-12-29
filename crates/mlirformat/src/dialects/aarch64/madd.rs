//! `aarch64.madd`：MADD（乘加），`madd <Rd>, <Rn>, <Rm>, <Ra>`；别名 `mul`（Ra 为零寄存器）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::reg::Gpr;
use super::threesrc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// MADD：乘加
#[mlir::op(
    "aarch64.madd",
    format = "$rn `,` $rm `,` $ra attr-dict `:` type($rn) `,` type($rm) `,` type($ra) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide,ra.wide}:1 0011011 000 rm:5 0 ra:5 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Madd {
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
    op: "aarch64.madd",
    mnemonic: "madd",
    alias: Some("mul"),
    op31: 0,
};

impl From<Fields> for Madd {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            ra: f.ra,
            rd: f.rd, ..Self::default()
        }
    }
}

impl Madd {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            ra: self.ra,
            rd: self.rd,
        }
    }
}

impl<'a> AsmParse<'a> for Madd {
    const MNEMONICS: &'static [&'static str] = &["madd", "mul"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Madd {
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
        check_asm_mc::<Madd>(&[("madd x0, x1, x2, x3", 0x9B02_0C20), ("mul w4, w5, w6", 0x1B06_7CA4)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Madd>(&["madd x0, x1, w2, x3", "mul x0, x1"]);
    }
}
