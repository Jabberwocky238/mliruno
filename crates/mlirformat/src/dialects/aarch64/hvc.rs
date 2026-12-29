//! `aarch64.hvc`：HVC，`hvc #imm16`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// HVC
#[mlir::op(
    "aarch64.hvc",
    format = "$imm attr-dict",
    mcfmt = "11010100 000 imm:16 000 10",
    traits(ReadsAny, WritesAny, VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Hvc {
    /// 16 位立即数
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.hvc", mnemonic: "hvc", kind: Kind::Exception(0xD400_0002) };

impl From<Fields> for Hvc {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Hvc {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Hvc {
    const MNEMONICS: &'static [&'static str] = &["hvc"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Hvc {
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
        check_asm_mc::<Hvc>(&[
            ("hvc #0x1", 0xD400_0022),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Hvc>(&["hvc #-1"]);
    }
}
