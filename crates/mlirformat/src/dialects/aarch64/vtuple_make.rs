//! `aarch64.vtuple`：把 2..=4 个同排列的向量寄存器组成一个连号元组（伪 op，没有编码）。寄存器分配尽量让各输入直接落在
//! 元组的对应寄存器上，把它合并掉；合并不了就在分配后拆成 `mov`。`tbl` / `tbx` 多表、`st2..4` 的源由它拼出。

use alloc::vec::Vec;

use mlircontext::ValueId;

use super::vtuple::VRegList;
use crate::mlir;

/// 组元组
#[mlir::op(
    "aarch64.vtuple",
    format = "$parts attr-dict `:` type($parts) `->` type($rd)",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct VTuple {
    /// 依次放进元组的寄存器（2..=4 个，同排列的 [`VReg`]）
    pub parts: Vec<ValueId>,
    /// 结果元组
    #[dtype]
    pub rd: VRegList,
}


// 分配后它就位地留在 IR 里（各单元已是结果 / 输入本身，见寄存器分配），发射时是 0 字节：汇编不打印、机器码不出字节；
// 也不会从汇编 / 机器码里读出来
impl<'a> crate::AsmParse<'a> for VTuple {
    const MNEMONICS: &'static [&'static str] = &[];

    fn asm_parse(_ctx: &mlircontext::Context, _ssa: &mut mlircontext::StaticSingleAssignment<'_>, p: &mut crate::AsmCursor<'_>) -> Result<Self, crate::ParseError> {
        p.err("aarch64.vtuple 不出现在汇编里")
    }
}

impl crate::AsmPrint for VTuple {
    fn asm_print(&self, _ctx: &mlircontext::Context, _ssa: &mlircontext::StaticSingleAssignment<'_>, _p: &crate::AsmPrinter) -> Result<alloc::string::String, crate::PrintError> {
        Ok(alloc::string::String::new())
    }
}

impl<'a> crate::MCParse<'a> for VTuple {
    const MATCH: &'static [(u64, u64)] = &[];

    fn mc_parse(_ctx: &mlircontext::Context, _ssa: &mut mlircontext::StaticSingleAssignment<'_>, p: &mut crate::McCursor<'_>) -> Result<Self, crate::ParseError> {
        p.err("aarch64.vtuple 不出现在机器码里")
    }
}

impl crate::MCPrint for VTuple {
    fn mc_print(&self, _ctx: &mlircontext::Context, _ssa: &mlircontext::StaticSingleAssignment<'_>, _out: &mut crate::McOut) -> Result<(), crate::PrintError> {
        Ok(())
    }
}
