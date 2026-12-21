//! `aarch64.dup_16b_lane`：DUP（element），`dup <Vd>.16b, <Vn>.b[<i>]`：第 i 道铺满各道。

use mlircontext::ValueId;

use super::vreg::{V16b, VLaneB};
use crate::{UImm, mlir};

/// DUP（element）：源的第 `index` 道（b）铺满 `16b`
#[mlir::op(
    "aarch64.dup_16b_lane",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`dup` $rd `,` $rn `[` $index `]`",
    mcfmt = "0 1 0 01110000 index:4 1 0 0000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct DupLane16b {
    /// 源 Vn
    #[dtype(reg = VLaneB)]
    pub rn: ValueId,
    /// 取的道
    pub index: UImm<4>,
    /// 结果 Vd
    #[dtype]
    pub rd: V16b,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<DupLane16b>(&[("dup v0.16b, v1.b[3]", 0x4E07_0420)]);
    }
}
