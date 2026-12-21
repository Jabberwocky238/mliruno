//! `aarch64.shl_16b`：SHL（向量，立即数），`shl <Vd>.16b, <Vn>.16b, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V16b};
use crate::{UImm, mlir};

/// SHL：各道左移常量位
#[mlir::op(
    "aarch64.shl_16b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`shl` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 0001 sh:3 01010 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ShlV16b {
    /// 源 Vn
    #[dtype(reg = V16b)]
    pub rn: ValueId,
    /// 移位量
    pub sh: UImm<3>,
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
        check_asm_mc::<ShlV16b>(&[("shl v0.16b, v1.16b, #3", 0x4F0B_5420)]);
    }
}
