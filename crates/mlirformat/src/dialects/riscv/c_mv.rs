//! `riscv.c_mv`：C.MV（C 扩展），`c.mv a0, a1`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::cform::{Fields, Form};
use super::reg::{AnyReg, Gpr};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.MV：寄存器拷贝，`add rd, x0, rs2`
#[mlir::op(
    "riscv.c_mv",
    format = "$rs2 attr-dict `:` type($rs2) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CMv {
    /// 源寄存器 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
}

const FORM: Form = Form { op: "riscv.c_mv", rvc: Rvc::Mv };

/// 结果寄存器（通用）
fn gpr(r: Option<AnyReg>) -> Gpr {
    match r {
        Some(AnyReg::X(g)) => g,
        _ => Gpr::default(),
    }
}

impl From<Fields> for CMv {
    fn from(f: Fields) -> Self {
        Self { rs2: f.srcs.first().copied().unwrap_or_default(), rd: gpr(f.rd), ..Self::default() }
    }
}

impl CMv {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.rs2], rd: Some(AnyReg::X(self.rd)), imm: 0 }
    }
}

impl<'a> AsmParse<'a> for CMv {
    const MNEMONICS: &'static [&'static str] = &["c.mv"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CMv {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CMv {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CMv {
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
        check_c::<CMv>(&[("c.mv a0, a1", &[0x2E, 0x85])]);
    }
}
