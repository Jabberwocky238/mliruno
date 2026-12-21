//! `aarch64.saddw2_4s`：SADDW2（向量）：4s 的高半有符号逐道加宽后加到 2d。

use mlircontext::ValueId;

use super::vreg::{V2d, V4s};
use crate::mlir;

/// SADDW2（向量）：4s 的高半有符号逐道加宽后加到 2d
#[mlir::op(
    "aarch64.saddw2_4s",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`saddw2` $rd `,` $rn `,` $rm",
    mcfmt = "0 1 0 01110 10 1 rm:5 0001 00 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Saddw2V4s {
    /// 源 Vn（宽的一边）
    #[dtype(reg = V2d)]
    pub rn: ValueId,
    /// 源 Vm（4s 的高半，有符号加宽）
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
        check_asm_mc::<Saddw2V4s>(&[("saddw2 v0.2d, v1.2d, v2.4s", 0x4EA21020)]);
    }
}
