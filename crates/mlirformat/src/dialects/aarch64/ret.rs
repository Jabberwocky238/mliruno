//! `aarch64.ret`：RET，`ret {<Xn>}`（默认 x30）。
//!
//! 编码与共用实现见 `branch_reg.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState, Traits, ValueId};

use super::branch_reg::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// RET
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ret {
    /// 返回地址
    pub rn: ValueId,
}

const FORM: Form = Form { op: "aarch64.ret", mnemonic: "ret", opc: 2 };

impl From<Fields> for Ret {
    fn from(f: Fields) -> Self {
        Self { rn: f.rn }
    }
}

impl Ret {
    fn fields(&self) -> Fields {
        Fields { rn: self.rn }
    }
}

impl<'a> Op<'a> for Ret {
    const NAME: &str = "ret";
    const DIALECT: &str = "aarch64";

    const TRAITS: &[&str] = &[Traits::IS_TERMINATOR];

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Ret {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ret {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ret {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ret {
    const MNEMONICS: &'static [&'static str] = &["ret"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Ret {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for Ret {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for Ret {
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
        check_asm_mc::<Ret>(&[("ret", 0xD65F_03C0), ("ret x5", 0xD65F_00A0)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Ret>(&["ret w5"]);
    }
}
