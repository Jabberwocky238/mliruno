//! `aarch64.sshr_2d`：SSHR（向量，立即数），`sshr <Vd>.2d, <Vn>.2d, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V2d};
use crate::{RShift, mlir};

/// SSHR：各道算术右移常量位
#[mlir::op(
    "aarch64.sshr_2d",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshr` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 1 sh:6 00000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SshrV2d {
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
        check_asm_mc::<SshrV2d>(&[("sshr v0.2d, v1.2d, #63", 0x4F41_0420)]);
    }
}
