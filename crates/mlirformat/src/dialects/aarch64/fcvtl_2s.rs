//! `aarch64.fcvtl_2s`：FCVTL：低半的两个 f32 变成两个 f64。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// 低半的两个 f32 变宽成两个 f64
#[mlir::op(
    "aarch64.fcvtl_2s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fcvtl` $rd `,` $rn",
    mcfmt = "0 0 0 01110 0 1 10000 10111 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtlV2s {
    /// 源 Vn
    #[dtype(reg = V2s)]
    pub rn: ValueId,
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
        check_asm_mc::<FcvtlV2s>(&[("fcvtl v0.2d, v1.2s", 0x0E61_7820)]);
    }
}
