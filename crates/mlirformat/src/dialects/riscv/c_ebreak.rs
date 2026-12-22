//! `riscv.c_ebreak`：C.EBREAK（C 扩展），`c.ebreak`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::Context;

use super::cform::{Fields, Form};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.EBREAK：断点，`ebreak`
#[mlir::op(
    "riscv.c_ebreak",
    format = "attr-dict"
)]
#[derive(PartialEq)]
pub struct CEbreak {}

const FORM: Form = Form { op: "riscv.c_ebreak", rvc: Rvc::Ebreak };

impl From<Fields> for CEbreak {
    fn from(_: Fields) -> Self {
        Self::default()
    }
}

impl CEbreak {
    fn fields(&self) -> Fields {
        Fields::default()
    }
}

impl<'a> AsmParse<'a> for CEbreak {
    const MNEMONICS: &'static [&'static str] = &["c.ebreak"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CEbreak {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CEbreak {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CEbreak {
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
        check_c::<CEbreak>(&[("c.ebreak", &[0x02, 0x90])]);
    }
}
