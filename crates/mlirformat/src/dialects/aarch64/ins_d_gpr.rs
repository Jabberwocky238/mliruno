//! `aarch64.ins_d_gpr`：INS（general），`mov <Vd>.d[<i>], <xn>`：通用寄存器的低位放进第 i 道，其余道不变。

use mlircontext::ValueId;

use super::reg::GprX;
use super::vreg::VLaneD;
use crate::{UImm, mlir};

/// INS（general）：第 `index` 道换成通用寄存器的低 64 位
#[mlir::op(
    "aarch64.ins_d_gpr",
    format = "$acc `,` $rn attr-dict `:` type($acc) `,` type($rn) `->` type($rd)",
    asmfmt = "`mov` $rd `[` $index `]` `,` $rn",
    mcfmt = "0 1 0 01110000 index:1 1000 0 0011 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct InsGprD {
    /// 原来的向量（寄存器与 `rd` 相同）
    #[dtype(reg = VLaneD)]
    pub acc: ValueId,
    /// 源 Rn
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 换的道
    pub index: UImm<1>,
    /// 结果 Vd
    #[dtype]
    pub rd: VLaneD,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<InsGprD>(&[("mov v0.d[1], x1", 0x4E18_1C20)]);
    }
}
