//! `aarch64.ins_d_lane`：INS（element），`mov <Vd>.d[<i>], <Vn>.d[0]`：源的第 0 道放进第 i 道，其余道不变。

use mlircontext::ValueId;

use super::vreg::VLaneD;
use crate::{UImm, mlir};

/// INS（element）：第 `index` 道换成源的第 0 道（浮点标量就在那里）
#[mlir::op(
    "aarch64.ins_d_lane",
    format = "$acc `,` $rn attr-dict `:` type($acc) `,` type($rn) `->` type($rd)",
    asmfmt = "`mov` $rd `[` $index `]` `,` $rn `[` $from `]`",
    mcfmt = "0 1 1 01110000 index:1 1000 0 from:1 000 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct InsLaneD {
    /// 原来的向量（寄存器与 `rd` 相同）
    #[dtype(reg = VLaneD)]
    pub acc: ValueId,
    /// 源 Vn（取第 0 道）
    #[dtype(reg = VLaneD)]
    pub rn: ValueId,
    /// 换的道
    pub index: UImm<1>,
    /// 取源的第几道
    pub from: UImm<1>,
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
        check_asm_mc::<InsLaneD>(&[("mov v0.d[1], v1.d[0]", 0x6E18_0420), ("mov v0.d[1], v1.d[1]", 0x6E18_4420)]);
    }
}
