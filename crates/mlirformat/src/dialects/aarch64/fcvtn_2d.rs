//! `aarch64.fcvtn_2d`：FCVTN：两个 f64 变成两个 f32，放进低半（高半清零）。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// 两个 f64 变窄成两个 f32，放进低半
#[mlir::op(
    "aarch64.fcvtn_2d",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fcvtn` $rd `,` $rn",
    mcfmt = "0 0 0 01110 0 1 10000 10110 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcvtnV2d {
    /// 源 Vn
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V2s,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -mattr=+neon -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FcvtnV2d>(&[("fcvtn v0.2s, v1.2d", 0x0E61_6820)]);
    }
}
