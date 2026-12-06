//! `x86.call`：CALL（rel32）：调用符号或已知位移，`call foo`。
//!
//! 编码与共用实现见 `ctrl.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::ctrl::{Fields, Form, Kind};
use super::symbol::PcRel;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// CALL：直接调用
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Call {
    /// 目标：符号（fixup `plt32`）或相对指令末尾的位移
    pub target: PcRel,
}

const FORM: Form = Form { op: "x86.call", kind: Kind::Call };

impl From<Fields> for Call {
    fn from(f: Fields) -> Self {
        Self { target: f.target }
    }
}

impl Call {
    fn fields(&self) -> Fields {
        Fields { target: self.target.clone(), ..Fields::default() }
    }
}

impl<'a> Op<'a> for Call {
    const NAME: &str = "call";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Call {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Call {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Call {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Call {
    const MNEMONICS: &'static [&'static str] = &["call"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Call {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Call {
    const MATCH: &'static [(u64, u64)] = &FORM.patterns();

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Call {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::rejects_asm;
    use super::*;

    #[test]
    fn rejects() {
        rejects_asm::<Call>(&["call rax"]);
    }
}
