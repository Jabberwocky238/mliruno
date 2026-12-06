//! `x86.ud2`：UD2：未定义指令（陷阱），`ud2`。
//!
//! 编码与共用实现见 `misc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::misc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// UD2：未定义指令（陷阱）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ud2 {}

const FORM: Form = Form { op: "x86.ud2", mnemonic: "ud2", bytes: &[0x0F, 0x0B] };

impl From<Fields> for Ud2 {
    fn from(_: Fields) -> Self {
        Self {}
    }
}

impl Ud2 {
    fn fields(&self) -> Fields {
        Fields
    }
}

impl<'a> Op<'a> for Ud2 {
    const NAME: &str = "ud2";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Ud2 {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ud2 {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ud2 {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ud2 {
    const MNEMONICS: &'static [&'static str] = &["ud2"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Ud2 {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print()
    }
}

impl<'a> MCParse<'a> for Ud2 {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Ud2 {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ud2>(&[
            ("ud2", &[0x0F, 0x0B]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ud2>(&["ud2 rax"]);
    }
}
