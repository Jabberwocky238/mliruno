//! `aarch64.shl_4s`：SHL（向量，立即数），`shl <Vd>.4s, <Vn>.4s, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V4s};
use crate::{UImm, mlir};

/// SHL：各道左移常量位
#[mlir::op(
    "aarch64.shl_4s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`shl` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 01 sh:5 01010 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ShlV4s {
    /// 源 Vn
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 移位量
    pub sh: UImm<5>,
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
        check_asm_mc::<ShlV4s>(&[("shl v0.4s, v1.4s, #7", 0x4F27_5420)]);
    }
}
