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
