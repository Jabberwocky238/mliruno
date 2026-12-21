//! `aarch64.sshr_4s`：SSHR（向量，立即数），`sshr <Vd>.4s, <Vn>.4s, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V4s};
use crate::{RShift, mlir};

/// SSHR：各道算术右移常量位
#[mlir::op(
    "aarch64.sshr_4s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshr` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 01 sh:5 00000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SshrV4s {
    /// 源 Vn
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<32>,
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
        check_asm_mc::<SshrV4s>(&[("sshr v0.4s, v1.4s, #31", 0x4F21_0420)]);
    }
}
