//! `riscv.ebreak`：EBREAK：断点，`ebreak`。
//!
//! 编码与共用实现见 `system.rs`。

use alloc::string::String;

use mlircontext::{Context, Op, Operation, OperationState};

use super::system::{Fields, Form};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, Cursor, IRParse, IRPrint, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, Printer, SsaCfg};

/// EBREAK：断点
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ebreak {
    /// 压缩编码：`None` 随方言（开了 C 就压），`Some(false)` 不压，`Some(true)` 必须压（`c.ebreak`）
    pub c: Option<bool>,
}

const FORM: Form = Form { op: "riscv.ebreak", mnemonic: "ebreak", bits: 0x0010_0073, fence: false, rvc: &[Rvc::Ebreak] };

impl From<Fields> for Ebreak {
    fn from(f: Fields) -> Self {
        Self { c: f.c }
    }
}

impl Ebreak {
    fn fields(&self) -> Fields {
        Fields { c: self.c, ..Fields::default() }
    }
}

impl<'a> Op<'a> for Ebreak {
    const NAME: &str = "ebreak";
    const DIALECT: &str = "riscv";

    fn state(&self) -> OperationState<'a> {
        FORM.state(&self.fields())
    }
}

impl<'a> TryFrom<&Operation<'a>> for Ebreak {
    type Error = ();

    fn try_from(op: &Operation<'a>) -> Result<Self, ()> {
        FORM.try_from(op).map(Self::from)
    }
}

impl<'a> IRParse<'a> for Ebreak {
    fn ir_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        FORM.ir_parse(ssa, p).map(Self::from)
    }
}

impl IRPrint for Ebreak {
    fn ir_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        FORM.ir_print(&self.fields(), ssa, p)
    }
}

impl<'a> AsmParse<'a> for Ebreak {
    const MNEMONICS: &'static [&'static str] = &["ebreak", "c.ebreak"];

    fn asm_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(p).map(Self::from)
    }
}

impl AsmPrint for Ebreak {
    fn asm_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields())
    }
}

impl<'a> MCParse<'a> for Ebreak {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern(), Rvc::Ebreak.pattern()];

    fn mc_parse(_ctx: &Context, _ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(p).map(Self::from)
    }
}

impl MCPrint for Ebreak {
    fn mc_print(&self, _ctx: &Context, _ssa: &SsaCfg<'_>, out: &mut McOut) -> Result<(), PrintError> {
        FORM.mc_print(&self.fields(), out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, check_rvc};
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
            ("ebreak", &[0x02, 0x90], "ebreak"),
            ("c.ebreak", &[0x02, 0x90], "ebreak"),
        ]);
    }
}
