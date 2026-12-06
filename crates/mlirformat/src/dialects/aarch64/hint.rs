//! `aarch64.hint`：HINT，`hint #imm`；别名 `nop`/`yield`/`wfe`/`wfi`/`sev`/`sevl`/`dgh`/`csdb`。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// HINT
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hint {
    /// hint 编号（0..128）
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.hint", mnemonic: "hint", kind: Kind::Hint };

impl From<Fields> for Hint {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm }
    }
}

impl Hint {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> Op<'a> for Hint {
    const NAME: &str = "hint";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Hint {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Hint {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Hint {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Hint {
    const MNEMONICS: &'static [&'static str] = &["hint", "nop", "yield", "wfe", "wfi", "sev", "sevl", "dgh", "csdb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Hint {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Hint {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Hint {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.bytes(&FORM.mc_print(&self.fields(), ssa)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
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
