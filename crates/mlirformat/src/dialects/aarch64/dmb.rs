//! `aarch64.dmb`：DMB，`dmb <option>|#imm`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// DMB
#[mlir::op(
    "aarch64.dmb",
    format = "$imm attr-dict",
    mcfmt = "11010101000000110011 imm:4 101 11111",
    traits(ReadsAny, WritesAny)
)]
#[derive(PartialEq)]
pub struct Dmb {
    /// 屏障选项（0..16）
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.dmb", mnemonic: "dmb", kind: Kind::Barrier(5) };

impl From<Fields> for Dmb {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Dmb {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Dmb {
    const MNEMONICS: &'static [&'static str] = &["dmb"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Dmb {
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
        check_asm_mc::<Dmb>(&[
            ("dmb ish", 0xD503_3BBF),
            ("dmb sy", 0xD503_3FBF),
            ("dmb #0", 0xD503_30BF),
            ("dmb oshld", 0xD503_31BF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Dmb>(&["dmb #16", "dmb foo", "dmb"]);
    }
}
