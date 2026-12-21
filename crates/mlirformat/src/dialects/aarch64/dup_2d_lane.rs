//! `aarch64.dup_2d_lane`：DUP（element），`dup <Vd>.2d, <Vn>.d[<i>]`：第 i 道铺满各道。

use mlircontext::ValueId;

use super::vreg::{V2d, VLaneD};
use crate::{UImm, mlir};

/// DUP（element）：源的第 `index` 道（d）铺满 `2d`
#[mlir::op(
    "aarch64.dup_2d_lane",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`dup` $rd `,` $rn `[` $index `]`",
    mcfmt = "0 1 0 01110000 index:1 1000 0 0000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct DupLane2d {
    /// 源 Vn
    #[dtype(reg = VLaneD)]
    pub rn: ValueId,
    /// 取的道
    pub index: UImm<1>,
    /// 结果 Vd
    #[dtype]
    pub rd: V2d,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<DupLane2d>(&[("dup v0.2d, v1.d[1]", 0x4E18_0420)]);
    }
}
