//! `aarch64.vtuple_get`：取元组的第 `index` 个寄存器（伪 op，没有编码）。寄存器分配后直接改成读对应的单个寄存器，
//! 不出指令。`ld2..4` 的结果由它拆开。

use mlircontext::ValueId;

use super::vreg::VReg;
use super::vtuple::VRegList;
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
