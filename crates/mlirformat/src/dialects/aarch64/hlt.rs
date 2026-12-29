//! `aarch64.hlt`：HLT，`hlt #imm16`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// HLT
#[mlir::op(
    "aarch64.hlt",
    format = "$imm attr-dict",
    mcfmt = "11010100 010 imm:16 000 00",
    traits(VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Hlt {
    /// 16 位立即数
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.hlt", mnemonic: "hlt", kind: Kind::Exception(0xD440_0000) };

impl From<Fields> for Hlt {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Hlt {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Hlt {
    const MNEMONICS: &'static [&'static str] = &["hlt"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Hlt {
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
        check_asm_mc::<Hlt>(&[
            ("hlt #0x7", 0xD440_00E0),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Hlt>(&["hlt #65536"]);
    }
}
