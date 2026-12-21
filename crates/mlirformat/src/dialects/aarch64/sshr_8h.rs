//! `aarch64.sshr_8h`：SSHR（向量，立即数），`sshr <Vd>.8h, <Vn>.8h, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V8h};
use crate::{RShift, mlir};

/// SSHR：各道算术右移常量位
#[mlir::op(
    "aarch64.sshr_8h",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`sshr` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 001 sh:4 00000 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SshrV8h {
    /// 源 Vn
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 移位量
    pub sh: RShift<16>,
    /// 结果 Vd
    #[dtype]
    pub rd: V8h,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SshrV8h>(&[("sshr v0.8h, v1.8h, #4", 0x4F1C_0420)]);
    }
}
