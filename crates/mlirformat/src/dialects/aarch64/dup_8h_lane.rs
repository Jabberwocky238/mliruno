//! `aarch64.dup_8h_lane`：DUP（element），`dup <Vd>.8h, <Vn>.h[<i>]`：第 i 道铺满各道。

use mlircontext::ValueId;

use super::vreg::{V8h, VLaneH};
use crate::{UImm, mlir};

/// DUP（element）：源的第 `index` 道（h）铺满 `8h`
#[mlir::op(
    "aarch64.dup_8h_lane",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`dup` $rd `,` $rn `[` $index `]`",
    mcfmt = "0 1 0 01110000 index:3 10 0 0000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct DupLane8h {
    /// 源 Vn
    #[dtype(reg = VLaneH)]
    pub rn: ValueId,
    /// 取的道
    pub index: UImm<3>,
    /// 结果 Vd
    #[dtype]
    pub rd: V8h,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<DupLane8h>(&[("dup v0.8h, v1.h[5]", 0x4E16_0420)]);
    }
}
