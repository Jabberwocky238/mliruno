//! `aarch64.xtn_4h`：XTN：u32 道截成 u16，放进低半（高半清零）。

use mlircontext::ValueId;

use super::vreg::{V4h, V4s};
use crate::mlir;

/// u32 道截成 u16，放进低半
#[mlir::op(
    "aarch64.xtn_4h",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`xtn` $rd `,` $rn",
    mcfmt = "0 0 0 01110 01 10000 10010 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct XtnV4h {
    /// 源 Vn
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V4h,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<XtnV4h>(&[("xtn v0.4h, v1.4s", 0x0E612820)]);
    }
}
