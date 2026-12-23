//! `riscv.c_jalr`：C.JALR（C 扩展），`c.jalr a1`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::cform::{Fields, Form};
use super::reg::{AnyReg, Gpr};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.JALR：间接调用，`jalr ra, 0(rs1)`
#[mlir::op(
    "riscv.c_jalr",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)"
)]
#[derive(PartialEq)]
pub struct CJalr {
    /// 被调用的地址所在的寄存器（结果是 ra）
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果：返回地址，固定是 ra
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.c_jalr", rvc: Rvc::Jalr };

impl From<Fields> for CJalr {
    fn from(f: Fields) -> Self {
        Self { rs1: f.srcs.first().copied().unwrap_or_default(), rd: Gpr::RA, ..Self::default() }
    }
}

impl CJalr {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.rs1], rd: Some(AnyReg::X(self.rd)), imm: 0 }
    }
}

impl<'a> AsmParse<'a> for CJalr {
    const MNEMONICS: &'static [&'static str] = &["c.jalr"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CJalr {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CJalr {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CJalr {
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
        check_c::<CJalr>(&[("c.jalr a1", &[0x82, 0x95])]);
    }
}
