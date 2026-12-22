//! `riscv.c_fsdsp`：C.FSDSP（C 扩展），`c.fsdsp fa0, 16(sp)`。注册了它，C 扩展里这种形式就算启用。
//!
//! 编码与共用实现见 `cform.rs`、`rvc.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::cform::{Fields, Form};
use super::rvc::Rvc;
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, MCParse, MCPrint, McCursor, McOut, ParseError, PrintError, SsaCfg, mlir};

/// C.FSDSP：以 sp 为基址存双精度，`fsd rs2, imm(sp)`
#[mlir::op(
    "riscv.c_fsdsp",
    format = "$data `,` $rs1 ` ` `[` `imm` `=` $imm `]` attr-dict `:` type($data) `,` type($rs1) `->` `(` `)`",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct CFsdsp {
    /// 存的数据
    #[dtype(reg = Fpr)]
    pub data: ValueId,
    /// 基址 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 偏移
    pub imm: i64,
}

const FORM: Form = Form { op: "riscv.c_fsdsp", rvc: Rvc::Fsdsp };

impl From<Fields> for CFsdsp {
    fn from(f: Fields) -> Self {
        Self { data: f.srcs.first().copied().unwrap_or_default(), rs1: f.srcs.get(1).copied().unwrap_or_default(), imm: f.imm, ..Self::default() }
    }
}

impl CFsdsp {
    fn fields(&self) -> Fields {
        Fields { srcs: alloc::vec![self.data, self.rs1], rd: None, imm: self.imm }
    }
}

impl<'a> AsmParse<'a> for CFsdsp {
    const MNEMONICS: &'static [&'static str] = &["c.fsdsp"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for CFsdsp {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

impl<'a> MCParse<'a> for CFsdsp {
    const MATCH: &'static [(u64, u64)] = &[FORM.pattern()];

    fn mc_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.mc_parse(ssa, p).map(Self::from)
    }
}

impl MCPrint for CFsdsp {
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
        check_c::<CFsdsp>(&[("c.fsdsp fa0, 16(sp)", &[0x2A, 0xA8])]);
    }
}
/// 写 rs1 + imm 处 8 字节
impl crate::MemAccess for CFsdsp {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: self.imm, ..crate::Access::write(self.rs1, crate::AccessSize::Fixed(Some(8))) }])
    }
}
