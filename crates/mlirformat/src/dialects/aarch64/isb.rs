//! `aarch64.isb`：ISB，`isb` / `isb #imm`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// ISB
#[mlir::op(
    "aarch64.isb",
    format = "$imm attr-dict",
    mcfmt = "11010101000000110011 imm:4 110 11111",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Isb {
    /// 屏障选项（0..16）
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.isb", mnemonic: "isb", kind: Kind::Barrier(6) };

impl From<Fields> for Isb {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Isb {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Isb {
    const MNEMONICS: &'static [&'static str] = &["isb"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Isb {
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
        check_asm_mc::<Isb>(&[
            ("isb", 0xD503_3FDF),
            ("isb #3", 0xD503_33DF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Isb>(&["isb #16", "isb ish"]);
    }
}
