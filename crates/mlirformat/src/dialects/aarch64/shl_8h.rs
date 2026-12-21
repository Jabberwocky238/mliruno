//! `aarch64.shl_8h`：SHL（向量，立即数），`shl <Vd>.8h, <Vn>.8h, #<n>`。

use mlircontext::ValueId;

use super::vreg::{V8h};
use crate::{UImm, mlir};

/// SHL：各道左移常量位
#[mlir::op(
    "aarch64.shl_8h",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`shl` $rd `,` $rn `,` `#` $sh",
    mcfmt = "0 1 0 011110 001 sh:4 01010 1 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ShlV8h {
    /// 源 Vn
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 移位量
    pub sh: UImm<4>,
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
        check_asm_mc::<ShlV8h>(&[("shl v0.8h, v1.8h, #5", 0x4F15_5420)]);
    }
}
