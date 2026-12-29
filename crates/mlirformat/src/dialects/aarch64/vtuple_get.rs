//! `aarch64.vtuple_get`：取元组的第 `index` 个寄存器（伪 op，没有编码）。寄存器分配后直接改成读对应的单个寄存器，
//! 不出指令。`ld2..4` 的结果由它拆开。

use mlircontext::ValueId;

use super::vreg::VReg;
use crate::mlir;

/// 取元组的第 `index` 个
#[mlir::op(
    "aarch64.vtuple_get",
    format = "$tuple attr-dict `:` type($tuple) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct VTupleGet {
    /// 元组
    #[dtype(reg = VRegList)]
    pub tuple: ValueId,
    /// 第几个（0 起）
    pub index: u8,
    /// 结果
    #[dtype]
    pub rd: VReg,
}


// 分配后它就位地留在 IR 里（各单元已是结果 / 输入本身，见寄存器分配），发射时是 0 字节：汇编不打印、机器码不出字节；
// 也不会从汇编 / 机器码里读出来
impl<'a> crate::AsmParse<'a> for VTupleGet {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &mlircontext::Context, _ssa: &mut mlircontext::StaticSingleAssignment<'_>, p: &mut crate::AsmCursor<'_>) -> Result<Self, crate::ParseError> {
        p.err("aarch64.vtuple_get 不出现在汇编里")
    }
}

impl crate::AsmPrint for VTupleGet {
    fn asm_print(&self, _ctx: &mlircontext::Context, _ssa: &mlircontext::StaticSingleAssignment<'_>, _p: &crate::AsmPrinter) -> Result<alloc::string::String, crate::PrintError> {
        Ok(alloc::string::String::new())
    }
}

impl<'a> crate::MCParse<'a> for VTupleGet {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &mlircontext::Context, _ssa: &mut mlircontext::StaticSingleAssignment<'_>, p: &mut crate::McCursor<'_>) -> Result<Self, crate::ParseError> {
        p.err("aarch64.vtuple_get 不出现在机器码里")
    }
}

impl crate::MCPrint for VTupleGet {
    fn mc_print(&self, _ctx: &mlircontext::Context, _ssa: &mlircontext::StaticSingleAssignment<'_>, _out: &mut crate::McOut) -> Result<(), crate::PrintError> {
        Ok(())
    }
}
