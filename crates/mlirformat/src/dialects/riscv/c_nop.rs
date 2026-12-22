//! `riscv.c_nop`：C.NOP（C 扩展），`c.nop`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::Context;

use super::cform::{Fields, Form};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.NOP：空操作，`addi x0, x0, 0`
#[mlir::op(
    "riscv.c_nop",
    format = "attr-dict"
)]
#[derive(PartialEq)]
pub struct CNop {}

const FORM: Form = Form { op: "riscv.c_nop", rvc: Rvc::Nop };

impl From<Fields> for CNop {
    fn from(_: Fields) -> Self {
        Self::default()
    }
}

impl CNop {
    fn fields(&self) -> Fields {
        Fields::default()
    }
}

impl<'a> AsmParse<'a> for CNop {
    const MNEMONICS: &'static [&'static str] = &["c.nop"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CNop {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CNop {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CNop {
    fn mc_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), ssa, out)
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::check_c;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+c,+d -show-encoding
    #[test]
    fn encodings() {
        check_c::<CNop>(&[("c.nop", &[0x01, 0x00])]);
    }
}
