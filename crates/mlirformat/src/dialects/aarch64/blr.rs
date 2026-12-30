//! `aarch64.blr`：BLR，`blr <Xn>`（写 x30）。
//!
//! 可带隐式读写（调用参数 / 返回值所在的物理寄存器），同 [`Bl`](super::Bl)。
//! IR 文字：` %n implicit(%a) : !aarch64.x<17>, !aarch64.x<0> -> !aarch64.x<30>, !aarch64.x<0>`

use alloc::vec::Vec;

use mlircontext::ValueId;

use super::reg::{DataReg, GprX, Lr};
use crate::{mlir, PhysRegs};

/// BLR
#[mlir::op(
    "aarch64.blr",
    format = "$rn (`implicit` `(` $implicit_uses^ `)`)? attr-dict `:` type($rn) (`,` type($implicit_uses)^)? `->` type($lr) (`,` type($implicit_defs)^)?",
    asmfmt = "`blr` $rn",
    mcfmt = "1101011 0 0 01 11111 000000 rn:5 00000",
    traits(ReadsAny, WritesAny, VolatileWrite, PhysRegs(implicit_defs))
)]
#[derive(PartialEq)]
pub struct Blr {
    /// 调用地址
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 隐式读（调用参数所在的物理寄存器）
    pub implicit_uses: Vec<ValueId>,
    /// 返回地址：固定写 x30
    #[dtype]
    pub lr: Lr,
    /// 隐式写（返回值所在的物理寄存器）
    #[dtype]
    pub implicit_defs: Vec<DataReg>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Blr>(&[("blr x17", 0xD63F_0220)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Blr>(&["blr w1", "blr sp"]);
    }
}
