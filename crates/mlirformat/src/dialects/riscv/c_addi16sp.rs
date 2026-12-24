//! `riscv.c_addi16sp`：C.ADDI16SP（C 扩展），`c.addi16sp sp, 32`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::cform::{Fields, Form};
use super::reg::{AnyReg, Gpr};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.ADDI16SP：sp 加非零立即数（×16），`addi sp, sp, imm`
#[mlir::op(
    "riscv.c_addi16sp",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CAddi16sp {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 立即数
    pub imm: i64,
}

const FORM: Form = Form { op: "riscv.c_addi16sp", rvc: Rvc::Addi16sp };

/// 结果寄存器（通用）
fn gpr(r: Option<AnyReg>) -> Gpr {
    match r {
        Some(AnyReg::X(g)) => g,
        _ => Gpr::default(),
    }
}

impl From<Fields> for CAddi16sp {
    fn from(f: Fields) -> Self {
        Self { rs1: f.srcs.first().copied().unwrap_or_default(), rd: gpr(f.rd), imm: f.imm, ..Self::default() }
    }
}

impl CAddi16sp {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.rs1], rd: Some(AnyReg::X(self.rd)), imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for CAddi16sp {
    const MNEMONICS: &'static [&'static str] = &["c.addi16sp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CAddi16sp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CAddi16sp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CAddi16sp {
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
        check_c::<CAddi16sp>(&[("c.addi16sp sp, 32", &[0x05, 0x61])]);
    }
}
