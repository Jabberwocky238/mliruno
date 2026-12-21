//! `aarch64.saddw_4h`：SADDW（向量）：4h 的低半有符号逐道加宽后加到 4s。

use mlircontext::ValueId;

use super::vreg::{V4h, V4s};
use crate::mlir;

/// SADDW（向量）：4h 的低半有符号逐道加宽后加到 4s
#[mlir::op(
    "aarch64.saddw_4h",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`saddw` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 0 01110 01 1 rm:5 0001 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SaddwV4h {
    /// 源 Vn（宽的一边）
    #[dtype(reg = V4s)]
    pub rn: ValueId,
    /// 源 Vm（4h 的低半，有符号加宽）
    #[dtype(reg = V4h)]
    pub rm: ValueId,
    /// 结果 Vd
    #[dtype]
    pub rd: V4s,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::check_asm_mc;
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SaddwV4h>(&[("saddw v0.4s, v1.4s, v2.4h", 0x0E621020)]);
    }
}
