//! `aarch64.sbcs`：SBCS（带进位减，设标志），`sbcs <Rd>, <Rn>, <Rm>`；别名 `ngcs`（Rn 为零寄存器）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::carry::{Fields, Form};
use super::reg::Gpr;
use super::reg::Nzcv;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// SBCS
#[mlir::op(
    "aarch64.sbcs",
    format = "$rn `,` $rm `,` $carry attr-dict `:` type($rn) `,` type($rm) `,` type($carry) `->` type($rd) `,` type($nzcv)",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 1 1 11010000 rm:5 000000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sbcs {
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
    /// 条件标志结果
    #[dtype]
    pub nzcv: Nzcv,
}

const FORM: Form = Form {
    op: "aarch64.sbcs",
    mnemonic: "sbcs",
    sub: true,
    flags: true,
};

impl From<Fields> for Sbcs {
    fn from(f: Fields) -> Self {
        Self {
            rn: f.rn,
            rm: f.rm,
            carry: f.carry,
            rd: f.rd, ..Self::default()
        }
    }
}

impl Sbcs {
    fn fields(&self) -> Fields {
        Fields {
            rn: self.rn,
            rm: self.rm,
            carry: self.carry,
            rd: self.rd,
        }
    }
}

impl<'a> AsmParse<'a> for Sbcs {
    const MNEMONICS: &'static [&'static str] = &["sbcs", "ngcs"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Sbcs {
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
        check_asm_mc::<Sbcs>(&[("sbcs w11, w12, w13", 0x7A0D_018B), ("ngcs w14, w15", 0x7A0F_03EE)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sbcs>(&["ngcs w0, x1"]);
    }
}
