//! `aarch64.ushr_4s`：USHR（向量，立即数），`ushr <Vd>.4s, <Vn>.4s, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V4s};
use crate::{RShift, mlir};

/// USHR：各道逻辑右移常量位
#[mlir::op(
    "aarch64.ushr_4s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`ushr` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 1 011110 01 sh:5 00000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UshrV4s {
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
        check_asm_mc::<UshrV4s>(&[("ushr v0.4s, v1.4s, #32", 0x6F20_0420)]);
    }
}
