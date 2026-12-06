//! `aarch64.dsb`：DSB，`dsb <option>|#imm`；别名 `ssbb`（#0）、`pssbb`（#4）。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// DSB
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dsb {
    /// 屏障选项（0..16）
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.dsb", mnemonic: "dsb", kind: Kind::Barrier(4) };

impl From<Fields> for Dsb {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm }
    }
}

impl Dsb {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> Op<'a> for Dsb {
    const NAME: &str = "dsb";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Dsb {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Dsb {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Dsb {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Dsb {
    const MNEMONICS: &'static [&'static str] = &["dsb", "ssbb", "pssbb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Dsb {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Dsb {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Dsb {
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
