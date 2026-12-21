//! `aarch64.shrn_2s`：SHRN（向量，立即数），`shrn <Vd>.2s, <Vn>.2d, #<n>`：右移后截成一半宽，放进低半。

use mlircontext::ValueId;

use super::vreg::{V2s, V2d};
use crate::{RShift, mlir};

/// SHRN：各道右移常量位再截成一半宽（结果放低 64 位）
#[mlir::op(
    "aarch64.shrn_2s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`shrn` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 0 0 011110 01 sh:5 10000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ShrnV2s {
    /// 源 Vn
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<32>,
    /// 结果 Vd
    #[dtype]
    pub rd: V2s,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<ShrnV2s>(&[("shrn v0.2s, v1.2d, #1", 0x0F3F_8420)]);
    }
}
