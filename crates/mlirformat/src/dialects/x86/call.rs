//! `x86.call`：CALL（rel32）：调用符号或已知位移，`call foo`。
//!
//! 编码与共用实现见 `ctrl.rs`。

use alloc::string::String;

use mlircontext::Context;

use super::symbol::PcRel;
use super::ctrl::{Fields, Form, Kind};
use super::sdm::{Args, Decoded, SdmOp};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// CALL：直接调用
#[mlir::op(
    "x86.call",
    generic_only,
    mcfmt = "E8 cd o32",
    op_en = "D"
)]
#[derive(PartialEq)]
pub struct Call {
    /// 目标：符号（fixup `plt32`）或相对指令末尾的位移
    #[attr]
    pub target: PcRel,
}

const FORM: Form = Form { op: "x86.call", kind: Kind::Call };

impl From<Fields> for Call {
    fn from(f: Fields) -> Self {
        Self { target: f.target, ..Self::default() }
    }
}

impl Call {
    fn fields(&self) -> Fields {
        Fields { target: self.target.clone(), ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for Call {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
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

#[cfg(test)]
mod tests {
    use super::super::test_util::rejects_asm;
    use super::*;

    #[test]
    fn rejects() {
        rejects_asm::<Call>(&["call rax"]);
    }
}
