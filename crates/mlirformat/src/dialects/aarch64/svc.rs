//! `aarch64.svc`：SVC，`svc #imm16`。

use alloc::string::String;

use mlircontext::Context;

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, ParseError, PrintError, SsaCfg, mlir};

/// SVC
#[mlir::op(
    "aarch64.svc",
    format = "$imm attr-dict",
    mcfmt = "11010100 000 imm:16 000 01"
)]
#[derive(PartialEq)]
pub struct Svc {
    /// 16 位立即数
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.svc", mnemonic: "svc", kind: Kind::Exception(0xD400_0001) };

impl From<Fields> for Svc {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Svc {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Svc {
    const MNEMONICS: &'static [&'static str] = &["svc"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Svc {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Svc>(&[
            ("svc #0", 0xD400_0001),
            ("svc #0xffff", 0xD41F_FFE1),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Svc>(&["svc #65536", "svc"]);
    }
}
