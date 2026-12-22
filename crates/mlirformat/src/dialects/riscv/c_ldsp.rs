//! `riscv.c_ldsp`：C.LDSP（C 扩展），`c.ldsp a0, 16(sp)`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::cform::{Fields, Form};
use super::reg::{AnyReg, Gpr};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.LDSP：以 sp 为基址取双字，`ld rd, imm(sp)`
#[mlir::op(
    "riscv.c_ldsp",
    format = "$rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($rs1) `->` type($rd)",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CLdsp {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 立即数
    pub imm: i64,
}

const FORM: Form = Form { op: "riscv.c_ldsp", rvc: Rvc::Ldsp };

/// 结果寄存器（通用）
fn gpr(r: Option<AnyReg>) -> Gpr {
    match r {
        Some(AnyReg::X(g)) => g,
        _ => Gpr::default(),
    }
}

impl From<Fields> for CLdsp {
    fn from(f: Fields) -> Self {
        Self { rs1: f.srcs.first().copied().unwrap_or_default(), rd: gpr(f.rd), imm: f.imm, ..Self::default() }
    }
}

impl CLdsp {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.rs1], rd: Some(AnyReg::X(self.rd)), imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for CLdsp {
    const MNEMONICS: &'static [&'static str] = &["c.ldsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CLdsp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CLdsp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CLdsp {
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
        check_c::<CLdsp>(&[("c.ldsp a0, 16(sp)", &[0x42, 0x65])]);
    }
}
/// 读 rs1 + imm 处 8 字节
impl crate::MemAccess for CLdsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm, ..crate::Access::read(self.rs1, crate::AccessSize::Fixed(Some(8))) }])
    }
}
