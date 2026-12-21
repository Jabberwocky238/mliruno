//! `aarch64.shl_2d`：SHL（向量，立即数），`shl <Vd>.2d, <Vn>.2d, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V2d};
use crate::{UImm, mlir};

/// SHL：各道左移常量位
#[mlir::op(
    "aarch64.shl_2d",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`shl` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 1 sh:6 01010 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ShlV2d {
    /// 源 Vn
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 移位量
    pub sh: UImm<6>,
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
        check_asm_mc::<ShlV2d>(&[("shl v0.2d, v1.2d, #9", 0x4F49_5420)]);
    }
}
