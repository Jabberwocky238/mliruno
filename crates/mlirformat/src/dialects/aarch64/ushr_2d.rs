//! `aarch64.ushr_2d`：USHR（向量，立即数），`ushr <Vd>.2d, <Vn>.2d, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V2d};
use crate::{RShift, mlir};

/// USHR：各道逻辑右移常量位
#[mlir::op(
    "aarch64.ushr_2d",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`ushr` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 1 011110 1 sh:6 00000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UshrV2d {
    /// 源 Vn
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<64>,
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
        check_asm_mc::<UshrV2d>(&[("ushr v0.2d, v1.2d, #1", 0x6F7F_0420)]);
    }
}
