//! `aarch64.brk`：BRK，`brk #imm16`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// BRK
#[mlir::op(
    "aarch64.brk",
    format = "$imm attr-dict",
    mcfmt = "11010100 001 imm:16 000 00",
    traits(VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Brk {
    /// 16 位立即数
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.brk", mnemonic: "brk", kind: Kind::Exception(0xD420_0000) };

impl From<Fields> for Brk {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Brk {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Brk {
    const MNEMONICS: &'static [&'static str] = &["brk"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Brk {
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
        check_asm_mc::<Brk>(&[
            ("brk #0x3e8", 0xD420_7D00),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Brk>(&["brk #65536"]);
    }
}
