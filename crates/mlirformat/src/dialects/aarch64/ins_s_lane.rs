//! `aarch64.ins_s_lane`：INS（element），`mov <Vd>.s[<i>], <Vn>.s[0]`：源的第 0 道放进第 i 道，其余道不变。

use mlircontext::ValueId;

use super::vreg::VLaneS;
use crate::{UImm, mlir};

/// INS（element）：第 `index` 道换成源的第 0 道（浮点标量就在那里）
#[mlir::op(
    "aarch64.ins_s_lane",
    format = "$acc `,` $rn attr-dict `:` type($acc) `,` type($rn) `->` type($rd)",
    asmfmt = "`mov` $rd `[` $index `]` `,` $rn `[` $from `]`",
    mcfmt = "0 1 1 01110000 index:2 100 0 from:2 00 1 rn:5 {rd,acc}:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct InsLaneS {
    /// 原来的向量（寄存器与 `rd` 相同）
    #[dtype(reg = VLaneS)]
    pub acc: ValueId,
    /// 源 Vn（取第 0 道）
    #[dtype(reg = VLaneS)]
    pub rn: ValueId,
    /// 换的道
    pub index: UImm<2>,
    /// 取源的第几道
    pub from: UImm<2>,
    /// 结果 Vd
    #[dtype]
    pub rd: VLaneS,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<InsLaneS>(&[("mov v0.s[2], v1.s[0]", 0x6E14_0420), ("mov v0.s[2], v1.s[3]", 0x6E14_6420)]);
    }
}
