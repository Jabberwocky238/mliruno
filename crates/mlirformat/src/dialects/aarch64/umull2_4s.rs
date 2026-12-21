//! `aarch64.umull2_4s`：UMULL2（向量）：两个 4×u32 的高半逐道相乘得 2×u64。

use mlircontext::ValueId;

use super::vreg::{V2d, V4s};
use crate::mlir;

/// UMULL2（向量）：两个 4×u32 的高半逐道相乘得 2×u64
#[mlir::op(
    "aarch64.umull2_4s",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umull2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 1 01110 10 1 rm:5 1100 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Umull2V4s {
    /// 源 Vn
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = V4s)]
    pub rm: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V2d,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Umull2V4s>(&[("umull2 v0.2d, v1.4s, v2.4s", 0x6EA2C020)]);
    }
}
