//! `aarch64.smc`：SMC，`smc #imm16`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// SMC
#[mlir::op(
    "aarch64.smc",
    format = "$imm attr-dict",
    mcfmt = "11010100 000 imm:16 000 11",
    traits(ReadsAny, WritesAny, VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Smc {
    /// 16 位立即数
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.smc", mnemonic: "smc", kind: Kind::Exception(0xD400_0003) };

impl From<Fields> for Smc {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Smc {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Smc {
    const MNEMONICS: &'static [&'static str] = &["smc"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Smc {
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
        check_asm_mc::<Smc>(&[
            ("smc #0x2", 0xD400_0043),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Smc>(&["smc #65536"]);
    }
}
