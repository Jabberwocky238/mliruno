//! `riscv.ebreak`：EBREAK：断点，`ebreak`。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment};

use super::c_ebreak::CEbreak;
use super::rvc::Rvc;
use super::system::{Fields, Form};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError};

/// EBREAK：断点
#[mlir::op(
    "riscv.ebreak",
    format = "attr-dict `:` `->` `(` `)`"
)]
#[derive(PartialEq)]
pub struct Ebreak {}

const FORM: Form = Form { op: "riscv.ebreak", mnemonic: "ebreak", bits: 0x0010_0073, fence: false };

impl From<Fields> for Ebreak {
    fn from(_: Fields) -> Self {
        Self::default()
    }
}

impl Ebreak {
    fn fields(&self) -> Fields {
        Fields::default()
    }
}

impl<'a> AsmParse<'a> for Ebreak {
    const MNEMONICS: &'static [&'static str] = &["ebreak"];

    fn asm_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Ebreak {
    fn asm_print(&self, _ctx: &Context, _ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Ebreak {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Ebreak {
    fn mc_print(&self, ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        let mut c = Rvc::new(ctx, ssa, out);
        if c.put(CEbreak::default()) {
            return Ok(());
        }
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, check_rvc};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Ebreak>(&[
            ("ebreak", 0x0010_0073),
        ]);
    }

    /// C 扩展：参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d,+c -show-encoding
    #[test]
    fn compressed() {
        check_rvc::<Ebreak>(&[
            ("ebreak", &[0x02, 0x90]),
        ]);
    }
}