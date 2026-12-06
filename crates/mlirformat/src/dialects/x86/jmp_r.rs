//! `x86.jmp_r`：JMP（寄存器）：间接跳转，终结 op，`jmp r64`。
//!
//! 编码与共用实现见 `ctrl.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, Traits, ValueId};

use super::ctrl::{Fields, Form, Kind};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// JMP：间接跳转
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JmpR {
    /// 目标地址寄存器的值
    pub src: ValueId,
}

const FORM: Form = Form { op: "x86.jmp_r", kind: Kind::JmpR };

impl From<Fields> for JmpR {
    fn from(f: Fields) -> Self {
        Self { src: f.src }
    }
}

impl JmpR {
    fn fields(&self) -> Fields {
        Fields { src: self.src, ..Fields::default() }
    }
}

impl<'a> Op<'a> for JmpR {
    const NAME: &str = "jmp_r";
    const DIALECT: &str = "x86";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for JmpR {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for JmpR {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for JmpR {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for JmpR {
    const MNEMONICS: &'static [&'static str] = &["jmp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for JmpR {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for JmpR {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for JmpR {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<JmpR>(&[
            ("jmp rax", &[0xFF, 0xE0]),
            ("jmp r15", &[0x41, 0xFF, 0xE7]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<JmpR>(&["jmp eax"]);
    }
}
