//! `aarch64.dsb`：DSB，`dsb <option>|#imm`；别名 `ssbb`（#0）、`pssbb`（#4）。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// DSB
#[mlir::op(
    "aarch64.dsb",
    format = "$imm attr-dict",
    mcfmt = "11010101000000110011 imm:4 100 11111",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Dsb {
    /// 屏障选项（0..16）
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.dsb", mnemonic: "dsb", kind: Kind::Barrier(4) };

impl From<Fields> for Dsb {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Dsb {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Dsb {
    const MNEMONICS: &'static [&'static str] = &["dsb", "ssbb", "pssbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Dsb {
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
        check_asm_mc::<Dsb>(&[
            ("dsb sy", 0xD503_3F9F),
            ("dsb ishst", 0xD503_3A9F),
            ("ssbb", 0xD503_309F),
            ("pssbb", 0xD503_349F),
            ("dsb #12", 0xD503_3C9F),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Dsb>(&["dsb #16"]);
    }
}
