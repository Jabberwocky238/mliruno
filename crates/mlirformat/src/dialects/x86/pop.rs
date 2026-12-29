//! `x86.pop`：POP：出栈，`pop r64`。
//!
//! 编码与共用实现见 `stack.rs`。

use alloc::format;
use alloc::string::String;

use mlircontext::{Context, StaticSingleAssignment, ValueId};

use super::reg::Gpr;
use super::sdm::{self, Track};
use super::common::name;
use super::stack::{SP, args, asm_reg, check_rsp, decoded_reg};
use crate::{AsmCursor, AsmParse, AsmPrint, AsmPrinter, McCursor, McOut, MCParse, MCPrint, mlir, ParseError, PrintError, Reg};

/// POP：出栈
#[mlir::op(
    "x86.pop",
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

// 没有 custom 形式
impl crate::IRParse<'_> for Pop {}

impl crate::IRPrint for Pop {
    const PRINT: Option<crate::PrintFn<Self>> = None;
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::__result_names);
}

const OP: &str = "x86.pop";

impl Pop {
    /// 目的寄存器（并核对进来的 rsp）
    fn reg(&self, ssa: &StaticSingleAssignment<'_>) -> Result<Gpr, PrintError> {
        check_rsp(ssa, self.rsp, OP)?;
        Ok(self.rd)
    }

    /// 读到寄存器 `r` 之后：读 rsp、登记写入
    fn read<'a>(r: Gpr, ssa: &mut StaticSingleAssignment<'_>, p: &mut impl Track) -> Self {
        let ty = SP.ty(ssa.cfg().interners());
        let rsp = p.read_reg(ssa, SP.unit(), ty);
        p.def_reg(Some(r.unit()));
        p.def_reg(Some(SP.unit()));
        Self { rsp, rd: r, sp: SP, ..Self::default() }
    }
}

const TABLE: sdm::Table = mlir::x86_table!("x86.pop", "64: 58+rd (O)");

impl MCPrint for Pop {
    fn mc_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, out: &mut McOut) -> Result<(), PrintError> {
        sdm::write_mc(&TABLE, &args(self.reg(ssa)?, OP)?, out)
    }
}

impl<'a> MCParse<'a> for Pop {
    const MATCH: &'static [(u64, u64)] = TABLE.patterns;

    fn mc_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut McCursor<'_>) -> Result<Self, ParseError> {
        let d = sdm::read_mc(&TABLE, p)?;
        let r = decoded_reg(&d, p, OP, true)?;
        Ok(Self::read(r, ssa, p))
    }
}

impl<'a> AsmParse<'a> for Pop {
    const MNEMONICS: &'static [&'static str] = &["pop"];

    fn asm_parse(_ctx: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut AsmCursor<'_>) -> Result<Self, ParseError> {
        let r = asm_reg(p, "pop", true)?;
        Ok(Self::read(r, ssa, p))
    }
}

impl AsmPrint for Pop {
    fn asm_print(&self, _ctx: &Context, ssa: &StaticSingleAssignment<'_>, _p: &AsmPrinter) -> Result<String, PrintError> {
        Ok(format!("pop {}", name(self.reg(ssa)?, OP)?))
    }
}

#[cfg(test)]
mod tests {
    use crate::dialects::x86::test_util::{check_asm_mc, rejects_asm};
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

    fn mem_access(&self, _: &StaticSingleAssignment<'_>, _: mlircontext::OpId) -> Option<alloc::vec::Vec<crate::Access>> {
        Some(alloc::vec![crate::Access { offset: 0, ..crate::Access::read(self.rsp, crate::AccessSize::Fixed(Some(8))) }])
    }
}
