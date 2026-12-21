//! `aarch64.xtn_8b`：XTN：u16 道截成 u8，放进低半（高半清零）。

use mlircontext::ValueId;

use super::vreg::{V8b, V8h};
use crate::mlir;

/// u16 道截成 u8，放进低半
#[mlir::op(
    "aarch64.xtn_8b",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`xtn` $rd `,` $rn",
    mcfmt = "0 0 0 01110 00 10000 10010 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct XtnV8b {
    /// 源 Vn
    #[dtype(reg = V8h)]
    pub rn: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V8b,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<XtnV8b>(&[("xtn v0.8b, v1.8h", 0x0E212820)]);
    }
}
