//! `aarch64.shrn_8b`：SHRN（向量，立即数），`shrn <Vd>.8b, <Vn>.8h, #<n>`：右移后截成一半宽，放进低半。

use mlircontext::ValueId;

use super::vreg::{V8b, V8h};
use crate::{RShift, mlir};

/// SHRN：各道右移常量位再截成一半宽（结果放低 64 位）
#[mlir::op(
    "aarch64.shrn_8b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`shrn` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 0 0 011110 0001 sh:3 10000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ShrnV8b {
    /// 源 Vn
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<8>,
    /// 结果 Vd
    #[dtype]
    pub rd: V8b,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<ShrnV8b>(&[("shrn v0.8b, v1.8h, #4", 0x0F0C_8420)]);
    }
}
