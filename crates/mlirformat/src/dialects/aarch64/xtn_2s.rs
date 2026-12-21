//! `aarch64.xtn_2s`：XTN：u64 道截成 u32，放进低半（高半清零）。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// u64 道截成 u32，放进低半
#[mlir::op(
    "aarch64.xtn_2s",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`xtn` $rd `,` $rn",
    mcfmt = "0 0 0 01110 10 10000 10010 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct XtnV2s {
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

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<XtnV2s>(&[("xtn v0.2s, v1.2d", 0x0EA12820)]);
    }
}
