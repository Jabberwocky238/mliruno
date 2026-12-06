//! `aarch64.dmb`：DMB，`dmb <option>|#imm`。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::system::{Fields, Form};
use super::system::Kind;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// DMB
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dmb {
    /// 屏障选项（0..16）
    pub imm: u16,
}

const FORM: Form = Form { op: "aarch64.dmb", mnemonic: "dmb", kind: Kind::Barrier(5) };

impl From<Fields> for Dmb {
    fn from(f: Fields) -> Self {
        Self { imm: f.imm }
    }
}

impl Dmb {
    fn fields(&self) -> Fields {
        Fields { imm: self.imm }
    }
}

impl<'a> Op<'a> for Dmb {
    const NAME: &str = "dmb";
    const DIALECT: &str = "aarch64";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Dmb {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Dmb {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Dmb {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Dmb {
    const MNEMONICS: &'static [&'static str] = &["dmb"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Dmb {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Dmb {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Dmb {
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
