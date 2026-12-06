//! `x86.syscall`：SYSCALL：系统调用，`syscall`。
//!
//! 编码与共用实现见 `misc.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::misc::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// SYSCALL：系统调用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Syscall {}

const FORM: Form = Form { op: "x86.syscall", mnemonic: "syscall", bytes: &[0x0F, 0x05] };

impl From<Fields> for Syscall {
    fn from(_: Fields) -> Self {
        Self {}
    }
}

impl Syscall {
    fn fields(&self) -> Fields {
        Fields
    }
}

impl<'a> Op<'a> for Syscall {
    const NAME: &str = "syscall";
    const DIALECT: &str = "x86";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Syscall {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Syscall {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Syscall {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Syscall {
    const MNEMONICS: &'static [&'static str] = &["syscall"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Syscall {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print()
    }
}

impl<'a> MCParse<'a> for Syscall {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Syscall {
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
        check_asm_mc::<Syscall>(&[
            ("syscall", &[0x0F, 0x05]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Syscall>(&["syscall rax"]);
    }
}
