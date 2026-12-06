//! `aarch64.br`：BR，`br <Xn>`。
//!
//! 编码与共用实现见 `branch_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, Traits, ValueId};

use super::branch_reg::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// BR
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Br {
    /// 跳转地址
    pub rn: ValueId,
}

const FORM: Form = Form { op: "aarch64.br", mnemonic: "br", opc: 0 };

impl From<Fields> for Br {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn }
    }
}

impl Br {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn }
    }
}

impl<'a> Op<'a> for Br {
    const NAME: &str = "br";
    const DIALECT: &str = "aarch64";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Br {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Br {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Br {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Br {
    const MNEMONICS: &'static [&'static str] = &["br"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Br {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Br {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Br {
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
        check_asm_mc::<Br>(&[("br x3", 0xD61F_0060), ("br x30", 0xD61F_03C0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Br>(&["br w3", "br"]);
    }
}
