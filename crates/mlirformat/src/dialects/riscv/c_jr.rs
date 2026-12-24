//! `riscv.c_jr`：C.JR（C 扩展），`c.jr a1`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::cform::{Fields, Form};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.JR：间接跳转，`jalr x0, 0(rs1)`
#[mlir::op(
    "riscv.c_jr",
    format = "$rs1 attr-dict `:` type($rs1) `->` `(` `)`",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct CJr {
    /// 跳转地址所在的寄存器
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
}

const FORM: Form = Form { op: "riscv.c_jr", rvc: Rvc::Jr };

impl From<Fields> for CJr {
    fn from(f: Fields) -> Self {
        Self { rs1: f.srcs.first().copied().unwrap_or_default(), ..Self::default() }
    }
}

impl CJr {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.rs1], rd: None, imm: 0 }
    }
}

impl<'a> AsmParse<'a> for CJr {
    const MNEMONICS: &'static [&'static str] = &["c.jr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CJr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CJr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CJr {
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
        check_c::<CJr>(&[("c.jr a1", &[0x82, 0x85])]);
    }
}
