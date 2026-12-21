//! `x86.push`：PUSH：压栈，`push r64`。
//!
//! 编码与共用实现见 `stack.rs`。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, ValueId};

use super::common::gpr_read;
use super::reg::{Gpr, Size};
use super::sdm::{Args, Decoded, SdmOp, Track};
use super::common::name;
use super::stack::{SP, args, asm_reg, check_rsp, decoded_reg};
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

const OP: &str = "x86.push";

impl Push {
    /// 源寄存器（并核对进来的 rsp）
    fn reg(&self, ssa: &SsaCfg<'_>) -> Result<Gpr, PrintError> {
        check_rsp(ssa, self.rsp, OP)?;
        gpr_read(ssa, self.src, Size::Q, OP)
    }

    /// 读到寄存器 `r` 之后：读源与 rsp、登记写入
    fn read<'a>(r: Gpr, ssa: &mut SsaCfg<'a>, p: &mut impl Track) -> Self {
        let src = p.read_reg(ssa, r.unit(), r.into());
        let rsp = p.read_reg(ssa, SP.unit(), SP.into());
        p.def_reg(Some(SP.unit()));
        Self { src, rsp, sp: SP, ..Self::default() }
    }
}

impl<'a> SdmOp<'a> for Push {
    fn sdm_args(&self, ssa: &SsaCfg<'_>) -> Result<Args, PrintError> {
        args(self.reg(ssa)?, OP)
    }

    fn from_sdm(d: Decoded, ssa: &mut SsaCfg<'a>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let r = decoded_reg(&d, p, OP, false)?;
        Ok(Self::read(r, ssa, p))
    }
}

impl<'a> AsmParse<'a> for Push {
    const MNEMONICS: &'static [&'static str] = &["push"];

    fn asm_parse(_ctx: &Context, ssa: &mut SsaCfg<'a>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let r = asm_reg(p, "push", false)?;
        Ok(Self::read(r, ssa, p))
    }
}

impl AsmPrint for Push {
    fn asm_print(&self, _ctx: &Context, ssa: &SsaCfg<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("push {}", name(self.reg(ssa)?, OP)?))
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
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
