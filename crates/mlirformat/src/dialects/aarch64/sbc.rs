//! `aarch64.sbc`：SBC（带进位减），`sbc <Rd>, <Rn>, <Rm>`；别名 `ngc`（Rn 为零寄存器）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::carry::{Fields, Form};
use super::reg::Gpr;
use super::reg::Nzcv;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// SBC
#[mlir::op(
    "aarch64.sbc",
    format = "$rn `,` $rm `,` $carry attr-dict `:` type($rn) `,` type($rm) `,` type($carry) `->` type($rd)",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 1 0 11010000 rm:5 000000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sbc {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 读入的条件标志（取进位 C）
    #[dtype(reg = Nzcv)]
    pub carry: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form {
    op: "aarch64.sbc",
    mnemonic: "sbc",
    sub: true,
    flags: false,
};

impl From<Fields> for Sbc {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            carry: f.carry,
            rd: f.rd, ..Self::default()
        }
    }
}

impl Sbc {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            carry: self.carry,
            rd: self.rd,
        }
    }
}

impl<'a> AsmParse<'a> for Sbc {
    const MNEMONICS: &'static [&'static str] = &["sbc", "ngc"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sbc {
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
        check_asm_mc::<Sbc>(&[("sbc x6, x7, x8", 0xDA08_00E6), ("ngc x9, x10", 0xDA0A_03E9)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sbc>(&["ngc x0, w1"]);
    }
}
