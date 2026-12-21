//! `aarch64.sshr_16b`：SSHR（向量，立即数），`sshr <Vd>.16b, <Vn>.16b, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V16b};
use crate::{RShift, mlir};

/// SSHR：各道算术右移常量位
#[mlir::op(
    "aarch64.sshr_16b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshr` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 0001 sh:3 00000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SshrV16b {
    /// 源 Vn
    #[dtype(reg = V16b)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<8>,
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
        check_asm_mc::<SshrV16b>(&[("sshr v0.16b, v1.16b, #3", 0x4F0D_0420)]);
    }
}
