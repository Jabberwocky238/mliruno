//! `aarch64.ins_b_lane`：INS（element），`mov <Vd>.b[<i>], <Vn>.b[0]`：源的第 0 道放进第 i 道，其余道不变。

use mlircontext::ValueId;

use super::vreg::VLaneB;
use crate::{UImm, mlir};

/// INS（element）：第 `index` 道换成源的第 0 道（浮点标量就在那里）
#[mlir::op(
    "aarch64.ins_b_lane",
    format = "$acc `,` $rn attr-dict `:` type($acc) `,` type($rn) `->` type($rd)",
    asmfmt = "`mov` $rd `[` $index `]` `,` $rn `[` $from `]`",
    mcfmt = "0 1 1 01110000 index:4 1 0 from:4 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct InsLaneB {
    /// 原来的向量（寄存器与 `rd` 相同）
    #[dtype(reg = VLaneB)]
    pub acc: ValueId,
    /// 源 Vn（取第 0 道）
    #[dtype(reg = VLaneB)]
    pub rn: ValueId,
    /// 换的道
    pub index: UImm<4>,
    /// 取源的第几道
    pub from: UImm<4>,
    /// 结果 Vd
    #[dtype]
    pub rd: VLaneB,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<InsLaneB>(&[("mov v0.b[5], v1.b[0]", 0x6E0B_0420), ("mov v0.b[5], v1.b[9]", 0x6E0B_4C20)]);
    }
}
