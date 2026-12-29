//! `x86.push`：PUSH：压栈，`push r64`。
//!
//! 编码与共用实现见 `stack.rs`。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::common::gpr_read;
use super::reg::{Gpr, Size};
use super::sdm::{self, Track};
use super::common::name;
use super::stack::{SP, args, asm_reg, check_rsp, decoded_reg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, Reg};

/// PUSH：压栈
#[mlir::op(
    "x86.push",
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

// 没有 custom 形式
impl crate::IRParse<'_> for Push {}

impl crate::IRPrint for Push {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}

const OP: &str = "x86.push";

impl Push {
    /// 源寄存器（并核对进来的 rsp）
    fn reg(&self, ssa: &StaticSingleAssignment<'_>) -> Result<Gpr, PrintError> {
        check_rsp(ssa, self.rsp, OP)?;
        gpr_read(ssa, self.src, Size::Q, OP)
    }

    /// 读到寄存器 `r` 之后：读源与 rsp、登记写入
    fn read<'a>(r: Gpr, ssa: &mut StaticSingleAssignment<'_>, p: &mut impl Track) -> Self {
        let ty = r.ty(ssa.cfg().interners());
        let src = p.read_reg(ssa, r.unit(), ty);
        let ty = SP.ty(ssa.cfg().interners());
        let rsp = p.read_reg(ssa, SP.unit(), ty);
        p.def_reg(Some(SP.unit()));
        Self { src, rsp, sp: SP, ..Self::default() }
    }
}

const TABLE: sdm::Table = mlir::x86_table!("x86.push", "64: 50+rd (O)");

impl MCPrint for Push {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&TABLE, &args(self.reg(ssa)?, OP)?, out)
    }
}

impl<'a> MCParse<'a> for Push {
    const MATCH: &'static [(u64, u64)] = TABLE.patterns;

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(&TABLE, p)?;
        let r = decoded_reg(&d, p, OP, false)?;
        Ok(Self::read(r, ssa, p))
    }
}

impl<'a> AsmParse<'a> for Push {
    const MNEMONICS: &'static [&'static str] = &["push"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let r = asm_reg(p, "push", false)?;
        Ok(Self::read(r, ssa, p))
    }
}

impl AsmPrint for Push {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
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

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: -8, ..crate::Access::write(self.rsp, crate::AccessSize::Fixed(Some(8))) }])
    }
}
