//! `x86.push`：PUSH：压栈，`push r64`。
//!
//! 编码与共用实现见 `stack.rs`。

use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::reg::Gpr;
use super::sdm::{Args, Decoded, SdmOp};
use super::stack::{Fields, Form, SP};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, ParseError, PrintError, SsaCfg, mlir};

/// PUSH：压栈
#[mlir::op(
    "x86.push",
    generic_only,
    mcfmt = "64: 50+rd",
    op_en = "O",
    traits(CustomMemAccess)
)]
#[derive(PartialEq)]
pub struct Push {
    /// 压入的寄存器的值
    #[dtype(reg = Gpr)]
    pub src: ValueId,
    /// 进来的 rsp
    #[dtype(reg = Gpr)]
    pub rsp: ValueId,
    /// 新的 rsp
    #[dtype]
    pub sp: Gpr,
}

const FORM: Form = Form { op: "x86.push", pop: false };

impl From<Fields> for Push {
    fn from(f: Fields) -> Self {
        Self { src: f.src, rsp: f.rsp, sp: SP, ..Self::default() }
    }
}

impl Push {
    fn fields(&self) -> Fields {
        Fields { src: self.src, rsp: self.rsp, ..Fields::default() }
    }
}

impl<'a> SdmOp<'a> for Push {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        FORM.args(&self.fields(), ssa)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        FORM.from_sdm(d, ssa, p).map(Self::from)
    }
}

impl<'a> AsmParse<'a> for Push {
    const MNEMONICS: &'static [&'static str] = &["push"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        FORM.asm_parse(ssa, p).map(Self::from)
    }
}

impl AsmPrint for Push {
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
        check_asm_mc::<Push>(&[
            ("push rbp", &[0x55]),
            ("push r12", &[0x41, 0x54]),
            ("push rax", &[0x50]),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Push>(&["push eax"]);
    }
}

/// 访存事实：写进来的 rsp 下方 8 字节
impl crate::MemAccess for Push {
    const ACCESS: Option<crate::MemAccessFn<Self>> = Some(Self::mem_access);

    fn mem_access(&self, _: &SsaCfg<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: -8, ..crate::Access::write(self.rsp, crate::AccessSize::Fixed(Some(8))) }])
    }
}
