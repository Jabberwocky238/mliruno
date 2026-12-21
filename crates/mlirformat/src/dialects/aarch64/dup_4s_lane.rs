//! `aarch64.dup_4s_lane`：DUP（element），`dup <Vd>.4s, <Vn>.s[<i>]`：第 i 道铺满各道。

use mlircontext::ValueId;

use super::vreg::{V4s, VLaneS};
use crate::{UImm, mlir};

/// DUP（element）：源的第 `index` 道（s）铺满 `4s`
#[mlir::op(
    "aarch64.dup_4s_lane",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`dup` $rd `,` $rn `[` $index `]`",
    mcfmt = "0 1 0 01110000 index:2 100 0 0000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct DupLane4s {
    /// 源 Vn
    #[dtype(reg = VLaneS)]
    pub rn: ValueId,
    /// 取的道
    pub index: UImm<2>,
    /// 结果 Vd
    #[dtype]
    pub rd: V4s,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<DupLane4s>(&[("dup v0.4s, v1.s[2]", 0x4E14_0420)]);
    }
}
