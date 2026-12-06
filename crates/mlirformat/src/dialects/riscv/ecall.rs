//! `riscv.ecall`：ECALL：系统调用，`ecall`。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::system::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// ECALL：系统调用
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ecall {}

const FORM: Form = Form { op: "riscv.ecall", mnemonic: "ecall", bits: 0x73, fence: false };

impl From<Fields> for Ecall {
    fn from(_: Fields) -> Self {
        Self {}
    }
}

impl Ecall {
    fn fields(&self) -> Fields {
        Fields::default()
    }
}

impl<'a> Op<'a> for Ecall {
    const NAME: &str = "ecall";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Ecall {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ecall {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ecall {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ecall {
    const MNEMONICS: &'static [&'static str] = &["ecall"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Ecall {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&Fields::default())
    }
}

impl<'a> MCParse<'a> for Ecall {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Ecall {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        out.u32_le(FORM.mc_print(&Fields::default())?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ecall>(&[
            ("ecall", 0x0000_0073),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ecall>(&["ecall a0"]);
    }
}
