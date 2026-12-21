//! `aarch64.shrn_4h`：SHRN（向量，立即数），`shrn <Vd>.4h, <Vn>.4s, #<n>`：右移后截成一半宽，放进低半。

use mlircontext::ValueId;

use super::vreg::{V4h, V4s};
use crate::{RShift, mlir};

/// SHRN：各道右移常量位再截成一半宽（结果放低 64 位）
#[mlir::op(
    "aarch64.shrn_4h",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`shrn` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 0 0 011110 001 sh:4 10000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ShrnV4h {
    /// 源 Vn
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<16>,
    /// 结果 Vd
    #[dtype]
    pub rd: V4h,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<ShrnV4h>(&[("shrn v0.4h, v1.4s, #16", 0x0F10_8420)]);
    }
}
