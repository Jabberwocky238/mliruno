//! `aarch64.uaddw_2s`：UADDW（向量）：2s 的低半无符号逐道加宽后加到 2d。

use mlircontext::ValueId;

use super::vreg::{V2d, V2s};
use crate::mlir;

/// UADDW（向量）：2s 的低半无符号逐道加宽后加到 2d
#[mlir::op(
    "aarch64.uaddw_2s",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`uaddw` $rd `,` $rn `,` $rm",
    mcfmt = "0 0 1 01110 10 1 rm:5 0001 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct UaddwV2s {
    /// 源 Vn（宽的一边）
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 源 Vm（2s 的低半，无符号加宽）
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
        check_asm_mc::<UaddwV2s>(&[("uaddw v0.2d, v1.2d, v2.2s", 0x2EA21020)]);
    }
}
