//! `x86.pop`：POP：出栈，`pop r64`。
//!
//! 编码与共用实现见 `stack.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::reg::Gpr;
use super::sdm::{Args, Decoded, SdmOp};
use super::stack::{Fields, Form, SP};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// POP：出栈
#[mlir::op(
    "x86.pop",
    generic_only,
    mcfmt = "64: 58+rd",
    op_en = "O",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct Pop {
    /// 进来的 rsp
    #[dtype(reg = Gpr)]
    pub rsp: ValueId,
    /// 目的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 新的 rsp
    #[dtype]
    pub sp: Gpr,
}

const FORM: Form = Form { op: "x86.pop", pop: true };

impl From<Fields> for Pop {
    fn from(f: Fields) -> Self {
        Self { rsp: f.rsp, rd: f.rd, sp: SP, ..Self::default() }
    }
}

impl Pop {
    fn fields(&self) -> Fields {
        Fields { rsp: self.rsp, rd: self.rd, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for Pop {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for Pop {
    const MNEMONICS: &'static [&'static str] = &["pop"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Pop {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        FORM.asm_print(&self.fields(), ssa)
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=x86_64 -x86-asm-syntax=intel -output-asm-variant=1 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Pop>(&[
            ("pop rbp", &[0x5D]),
            ("pop r15", &[0x41, 0x5F]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Pop>(&["pop eax", "pop rsp"]);
    }
}

/// 访存事实：读进来的 rsp 处 8 字节
impl crate::MemAccess for Pop {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: 0, ..crate::Access::read(self.rsp, crate::AccessSize::Fixed(Some(8))) }])
    }
}
