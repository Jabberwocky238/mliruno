//! `aarch64.hint`：HINT，`hint #imm`；别名 `nop`/`yield`/`wfe`/`wfi`/`sev`/`sevl`/`dgh`/`csdb`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, mlir, ParseError, PrintError};

/// HINT
#[mlir::op(
    "aarch64.hint",
    format = "$imm attr-dict",
    mcfmt = "11010101000000110010 imm:7 11111",
    traits(VolatileWrite)
)]
#[derive(PartialEq)]
pub struct Hint {
    /// hint 编号（0..128）
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.hint", mnemonic: "hint", kind: Kind::Hint };

impl From<Fields> for Hint {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm, ..Self::default() }
    }
}

impl Hint {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for Hint {
    const MNEMONICS: &'static [&'static str] = &["hint", "nop", "yield", "wfe", "wfi", "sev", "sevl", "dgh", "csdb"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Hint {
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
        check_asm_mc::<Hint>(&[
            ("nop", 0xD503_201F),
            ("yield", 0xD503_203F),
            ("wfe", 0xD503_205F),
            ("wfi", 0xD503_207F),
            ("sev", 0xD503_209F),
            ("sevl", 0xD503_20BF),
            ("dgh", 0xD503_20DF),
            ("hint #7", 0xD503_20FF),
            ("hint #17", 0xD503_223F),
            ("csdb", 0xD503_229F),
            ("hint #127", 0xD503_2FFF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Hint>(&["hint #128", "nop x0"]);
    }
}
