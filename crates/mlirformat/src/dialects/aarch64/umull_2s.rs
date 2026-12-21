//! `aarch64.umull_2s`：UMULL（向量）：两个 2×u32 逐道相乘得 2×u64。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// UMULL（向量）：两个 2×u32 逐道相乘得 2×u64
#[mlir::op(
    "aarch64.umull_2s",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`umull` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 1 01110 10 1 rm:5 1100 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UmullV2s {
    /// 源 Vn
    #[dtype(reg = V2s)]
    pub rn: ValueId,
    /// 源 Vm
    #[dtype(reg = V2s)]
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
        check_asm_mc::<UmullV2s>(&[("umull v0.2d, v1.2s, v2.2s", 0x2EA2C020)]);
    }
}
